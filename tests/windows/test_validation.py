"""Offline controls: no SSH, user windows, scheduler or live browser."""
import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock, patch

SCRIPTS = Path(__file__).resolve().parents[2] / 'scripts'
sys.path.insert(0, str(SCRIPTS))
from windows_cleanup import finish_resources
from windows_remote import powershell_command
from windows_validation import TargetRejected, finalize, select_page


def script(name):
    spec = importlib.util.spec_from_file_location(name, SCRIPTS / (name + '.py'))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


smoke = script('windows-cdp-smoke')
summary = script('summarize-windows-tests')
URL = 'file:///qa/owned.html'
SPEC = dict(name='QA', exe=r'C:\QA\a.exe', target_url=URL)
PAGE = dict(type='page', id='A', title='QA', url=URL)
PEER = dict(PAGE, id='B', url='file:///qa/peer.html')
OWNER = dict(pid=12, started=123456, sessionId=3, runId='a' * 32)


def verified():
    actions = dict(apply='applied', update='updated', remove='removed', again='absent')
    checks = {k: dict(id='owned', status=v) for k, v in actions.items()}
    checks.update(before=dict(nodes=0), mounted=dict(nodes=2, background='rgb(76, 85, 213)'),
                  interaction=dict(nodes=2, clicks='1'), updated=dict(nodes=2, clicks='0'),
                  after=dict(nodes=0))
    return dict(passed=True, cleaned=True, id='owned', verifiedTarget='A', checks=checks)


def record():
    return dict(schema=2, application=SPEC, run_id=OWNER['runId'], launch=OWNER, tunnel_closed=True,
                route='CDP/SSH', pages=[PAGE, PEER], selected='A', owner_verified=True,
                verification=verified(), verification_exit=0,
                cleanup=dict(OWNER, exited=True, tracked=True, task_removed=True, no_remaining=True, listener_closed=True))


class ValidationTests(unittest.TestCase):
    def test_exact_one(self):
        for pages in [[PAGE, PEER], [PEER, PAGE]]:
            self.assertEqual(select_page(SPEC, pages), PAGE)
        for target, pages in [({}, [PAGE]), (dict(target_url=None), [PAGE]),
                              (dict(target_url=''), [PAGE]), (dict(target_url='relative'), [PAGE]),
                              (SPEC, [PEER]), (SPEC, [PAGE, dict(PAGE, id='B')]),
                              (SPEC, [PAGE, dict(PEER, id='A')])]:
            with self.subTest(target=target, pages=pages), self.assertRaises(TargetRejected):
                select_page(target, pages)

    def test_runner_never_dispatches_missing_or_duplicate_target(self):
        for pages, expected in [([PEER], 'target-not-found'),
                                ([PAGE, dict(PAGE, id='B')], 'target-ambiguous')]:
            with self.subTest(expected=expected), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                plan = root / 'plan.json'
                plan.write_text(json.dumps([SPEC]))
                calls = []

                def remote(ssh, command, timeout):
                    calls.append(command)
                    self.assertLess(len(powershell_command(command)), 7700)
                    if 'TcpListener' in command:
                        return {'port': 40001}
                    if 'Start-ScheduledTask' in command:
                        return dict(OWNER, runId=marker.hex)
                    if '/json/list' in command:
                        return pages
                    if 'task_removed' in command:
                        return {}
                    self.fail('unexpected verification invocation')

                marker = smoke.uuid.uuid4()
                args = ['smoke', '--host', 'fake', '--user', 'qa', '--native-root', 'fixture',
                        '--plan', str(plan), '--output', str(root), '--remote-root', r'C:\QA']
                with (patch.object(sys, 'argv', args), patch.object(smoke, 'run_powershell', remote),
                      patch.object(smoke.uuid, 'uuid4', return_value=marker),
                      patch.dict(smoke.os.environ, INJECTRA_CACHE_DIR=tmp),
                      patch.object(smoke.time, 'monotonic', side_effect=range(1, 100)),
                      patch.object(smoke.time, 'sleep')):
                    smoke.main()
                r = json.loads(next(root.glob('QA-*/result.json')).read_text())
                self.assertEqual((r['status'], r['certainty'], r['passed']), (expected, 'NotExecuted', False))
                self.assertNotIn('selected', r)
                self.assertIn('task_removed', calls[-1])

    def test_cleanup_is_required_even_with_exit_zero(self):
        for change in [dict(exited=False, closed_requested=True), dict(task_removed=False), dict(tracked=False),
                       dict(listener_closed=False), dict(no_remaining=False), dict(runId='old'),
                       dict(pid=42), dict(sessionId=0), dict(started=888)]:
            r = record()
            r['cleanup'].update(change)
            finalize(r)
            self.assertTrue(r['behavior_passed'])
            self.assertFalse(r['passed'])
            self.assertFalse(summary.classify(r)[2])

    def test_action_receipts_do_not_replace_behavior(self):
        for missing in ['before', 'interaction', 'updated', 'after', 'again']:
            r = record()
            del r['verification']['checks'][missing]
            finalize(r)
            self.assertFalse(r['passed'], missing)
        for protocol in ['bidi', 'marionette']:
            r = record()
            r.update(route='Gecko/' + protocol, verification=dict(
                passed=True, protocol=protocol, cleaned=True, checks=['fixture']))
            finalize(r)
            self.assertTrue(r['passed'])
            r['verification']['cleaned'] = False
            finalize(r)
            self.assertFalse(r['passed'])
        for change in [dict(cleanup=None), dict(cleanup_error='missing'), dict(tunnel_closed=False),
                       dict(verification=None), dict(verification_exit=2), dict(selected='B'),
                       dict(verification=dict(verified(), cleaned=False)), dict(owner_verified=False)]:
            r = dict(record(), **change)
            finalize(r)
            self.assertFalse(r['passed'], change)

    def test_no_launch_receipt_and_tunnel_error_still_trigger_reconciliation(self):
        remote, tunnel = Mock(return_value={}), Mock()
        tunnel.wait.side_effect = TimeoutError('tunnel')
        r = dict(task_requested=True, remote_root='fixture', task='task', port=1, run_id='marker')
        finish_resources(r, tunnel, remote)
        remote.assert_called_once()
        self.assertIn('task_removed', remote.call_args.args[0])
        finalize(r)
        self.assertFalse(r['passed'])
        self.assertFalse(r['tunnel_closed'])

    def test_snapshot_preserves_all_trials_and_never_upgrades_old_records(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'plan.json').write_text(json.dumps([SPEC]))
            for case in ['legacy', 'unconfirmed', 'other-target', 'ok']:
                r = record()
                finalize(r)
                self.assertTrue(r['passed'])
                if case == 'legacy':
                    r.pop('schema')
                if case == 'unconfirmed':
                    r['cleanup_error'] = 'late error'
                if case == 'other-target':
                    r['application'] = dict(SPEC, target_url=PEER['url'])
                (root / case).mkdir()
                (root / case / 'result.json').write_text(json.dumps(r))
                body, stats = summary.summarize(root)
                self.assertEqual(stats['lifecycle_passed'], int(case == 'ok'))
                self.assertEqual(stats['page_positive'], 1)
            self.assertIn('legacy', body)
            self.assertIn('unconfirmed', body)
            self.assertNotIn('other-target', body)
            self.assertEqual(summary.summarize(root), (body, stats))
