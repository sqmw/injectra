"""Summarize evidence without upgrading historical page checks to lifecycle passes."""
import argparse
import json
import ntpath
from pathlib import Path

from windows_validation import behavior_passed, complete


def read_result(path):
    try:
        value = json.loads(path.read_text(encoding='utf-8-sig'))
        return value if isinstance(value, dict) else {}
    except (OSError, ValueError):
        return {}


def key(spec):
    return (spec['name'], ntpath.normcase(ntpath.normpath(spec.get('exe') or '')),
            spec.get('protocol', 'cdp'), spec.get('target_url'), spec.get('version'))


def classify(report):
    verification = report.get('verification')
    if report.get('page_injection') is False or (
            isinstance(verification, dict) and verification.get('pageInjection') is False):
        return '非页面验证', False, False
    if report.get('schema') != 2:
        if report.get('passed') is True:
            return '历史页面正向记录，恢复未复核', True, False
        return '历史未通过', False, False
    if complete(report) and report.get('passed') is True:
        return '完整通过', True, True
    if behavior_passed(report):
        return '页面通过，恢复或完整回执未确认', True, False
    return '未完整通过', False, False


def summarize(root):
    plan = json.loads((root / 'plan.json').read_text(encoding='utf-8-sig'))
    reports = []
    for file in sorted(root.rglob('result.json')):
        report = read_result(file)
        app = report.get('application')
        if isinstance(app, dict) and isinstance(app.get('name'), str):
            reports.append((file.relative_to(root), report))
    lines = ['# Windows 逐运行证据快照', '',
             '每条记录独立判定。按应用名去重的统计表示至少有一条对应证据，不覆盖其他运行的失败或未确认状态。',
             '', '| 应用 | 判定 | 路线与原状态 | 控制方式 | 证据 |', '| --- | --- | --- | --- | --- |']
    positive, passed = set(), set()
    for spec in plan:
        name = spec['name']
        candidates = [(file, r) for file, r in reports if key(r['application']) == key(spec)]
        for file, report in candidates:
            status, page_ok, full = classify(report)
            if page_ok:
                positive.add(name)
            if full:
                passed.add(name)
            route = report.get('route', '—')
            mode = (report.get('verification') or {}).get('mode') if isinstance(report.get('verification'), dict) else None
            if mode:
                route += ' / ' + mode
            lines.append(f"| {name} | {status} | {route} · {report.get('status', '—')} | "
                         f"{report.get('controller_platform', '—')} | {file} |")
        experiments = []
        for case in sorted((root / 'bootstrap').glob('*')):
            if case.name.rsplit('-', 1)[0] != name:
                continue
            result = read_result(case / 'result.json')
            if result.get('passed') is True and result.get('target') == 'windows' and read_result(case / 'prepare.json'):
                experiments.append(case)
                lines.append(f"| {name} | 历史实验页面证据 | pre-runtime | Mac Rust Bootstrap | {case.relative_to(root)} |")
                positive.add(name)
        if not candidates and not experiments:
            lines.append(f"| {name} | {spec.get('status','待对应路线尝试')} | — | — | — |")
    counts = dict(page_positive=len(positive), lifecycle_passed=len(passed), listed=len(plan))
    lines.extend(['', f'含历史及实验的页面正向证据覆盖 {len(positive)} 个应用名。'
                  f'完整生命周期通过 {len(passed)} 个应用名。测试客户端与正式 CLI 按路线分列。', ''])
    return '\n'.join(lines), counts


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--evidence-root', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    body, counts = summarize(args.evidence_root)
    args.output.write_text(body, encoding='utf-8')
    print(json.dumps({**counts, 'output': str(args.output)}))
