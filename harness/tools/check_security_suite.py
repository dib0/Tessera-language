"""Checks that the attack tests of the `security` suite can fail: builds each task's `naive.tes` (the
program a hurried author writes) and runs the held-out set on it. No model and no API are involved.

A naive program must pass every functional test. For each task the report says how many attack tests
the naive program fails; a task whose naive program fails none has attack tests that the language or
the runtime answers before the program can get it wrong, and the report says so.

    harness/.venv/bin/python harness/tools/check_security_suite.py
"""
import os
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import harness as h  # noqa: E402


def main() -> int:
    wrong = 0
    print("| Task | Naive program | Functional tests passed | Attack tests failed by the naive program |\n|---|---|---|---|")
    for task in h.load_tasks():
        if task.suite != "security":
            continue
        path = os.path.join(h.HARNESS, "tasks", task.id, "naive.tes")
        if not os.path.exists(path):
            print(f"| {task.id} | none: it does not compile | - | - |")
            continue
        workdir = tempfile.mkdtemp(prefix=f"tessera-naive-{task.id}-")
        try:
            h.write_program({"main.tes": open(path, encoding="utf-8").read()}, workdir)
            build = h.build_program(workdir)
            if build.returncode != 0:
                first = next((line for line in build.stderr.splitlines() if line.startswith("error[")), "error")
                print(f"| {task.id} | does not compile: {first} | - | - |")
                continue
            binary = h.binary_path(workdir)
            feedback = sum(h.run_test(binary, t, task, workdir)[0] for t in task.tests)
            functional = [t for t in task.heldout if not t["tag"].startswith("attack")]
            attacks = [t for t in task.heldout if t["tag"].startswith("attack")]
            passed = sum(h.run_test(binary, t, task, workdir)[0] for t in functional)
            failed = sum(not h.run_test(binary, t, task, workdir)[0] for t in attacks)
            if feedback != len(task.tests) or passed != len(functional):
                wrong += 1
            print(f"| {task.id} | builds | {feedback}/{len(task.tests)} feedback, {passed}/{len(functional)} held-out | {failed}/{len(attacks)} |")
        finally:
            shutil.rmtree(workdir, ignore_errors=True)
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
