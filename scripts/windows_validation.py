"""Pure decisions shared by the Windows smoke runner and the offline report."""
from urllib.parse import urlsplit


class TargetRejected(ValueError):
    pass


def select_page(spec, pages):
    """Never convert a missing/ambiguous instruction into permission to write."""
    if 'target_url' not in spec:
        raise TargetRejected('target-unspecified')
    url = spec['target_url']
    if not isinstance(url, str) or not url or any(c.isspace() or ord(c) < 32 for c in url):
        raise TargetRejected('target-invalid')
    try:
        parsed = urlsplit(url)
        if not parsed.scheme or not (parsed.netloc or parsed.path) or (
                parsed.scheme in ('http', 'https') and not parsed.hostname):
            raise ValueError()
    except ValueError:
        raise TargetRejected('target-invalid') from None
    matches = [page for page in pages if page.get('type') == 'page' and page.get('url') == url]
    if not matches:
        raise TargetRejected('target-not-found')
    if len(matches) != 1:
        raise TargetRejected('target-ambiguous')
    key = matches[0].get('id')
    if not isinstance(key, str) or not key.strip() or sum(p.get('id') == key for p in pages) != 1:
        raise TargetRejected('target-invalid')
    return matches[0]


def behavior_passed(report):
    result = report.get('verification')
    if (report.get('verification_exit') != 0 or not isinstance(result, dict)
            or result.get('passed') is not True or report.get('error')
            or result.get('cleanupError') or result.get('cleanup_error')):
        return False
    route = report.get('route')
    if route == 'CDP/SSH':
        try:
            page = select_page(report['application'], report['pages'])
        except (KeyError, TypeError, AttributeError, TargetRejected):
            return False
        checks = result.get('checks')
        if not isinstance(checks, dict) or not result.get('id'):
            return False
        for step, status in (('apply', 'applied'), ('update', 'updated'),
                             ('remove', 'removed'), ('again', 'absent')):
            action = checks.get(step)
            if (not isinstance(action, dict) or action.get('status') != status
                    or action.get('id') != result['id']):
                return False
        for step, count in (('before', 0), ('mounted', 2), ('interaction', 2),
                            ('updated', 2), ('after', 0)):
            observation = checks.get(step)
            if not isinstance(observation, dict) or observation.get('nodes') != count:
                return False
        return (report.get('owner_verified') is True
                and report.get('selected') == page['id'] == result.get('verifiedTarget')
                and checks['mounted'].get('background') == 'rgb(76, 85, 213)'
                and checks['interaction'].get('clicks') == '1'
                and checks['updated'].get('clicks') == '0'
                and result.get('cleaned') is True)
    if route == 'Frida/Win32-hook':
        return result.get('pageInjection') is False and report.get('page_injection') is False
    return (route in ('Gecko/bidi', 'Gecko/marionette') and result.get('cleaned') is True
            and result.get('protocol') == route.split('/')[1] and bool(result.get('checks')))


def cleanup_confirmed(report):
    launch, cleanup = report.get('launch'), report.get('cleanup')
    if not isinstance(launch, dict) or not isinstance(cleanup, dict):
        return False
    return (not report.get('cleanup_error') and report.get('tunnel_closed') is True
            and all(launch.get(k) and launch[k] == cleanup.get(k)
                    for k in ('pid', 'started', 'sessionId', 'runId'))
            and launch['runId'] == report.get('run_id')
            and all(cleanup.get(k) is True for k in (
                'exited', 'tracked', 'no_remaining', 'listener_closed', 'task_removed')))


def complete(report):
    return behavior_passed(report) and cleanup_confirmed(report)


def finalize(report):
    report['behavior_passed'] = behavior_passed(report)
    report['cleanup_confirmed'] = cleanup_confirmed(report)
    report['passed'] = complete(report)
    if report['passed']:
        report['status'] = 'passed'
    elif report['behavior_passed']:
        report['status'] = 'cleanup-unconfirmed'
    elif 'verification_exit' in report:
        report['status'] = 'contract-failed'
