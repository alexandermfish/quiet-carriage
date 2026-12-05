import json
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).parents[1]))
import resources
import native_window


class ResourceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.folder = Path(self.temp.name)
        self.binary = self.folder / 'fixture'

    def fixture(self, body):
        self.binary.write_text('#!/usr/bin/env python3\n' + body)
        self.binary.chmod(0o700)

    def test_proc_comm_parentheses_and_cpu_rss_units(self):
        fields = ['0'] * 22
        fields[0], fields[11], fields[12], fields[19], fields[21] = 'S', '150', '50', '987', '256'
        result = resources.parse_stat('123 (name with ) spaces) ' + ' '.join(fields), 100, 4096)
        self.assertEqual(result, {'cpu_seconds': 2, 'rss_mib': 1, 'start_ticks': 987})
        fields[0] = 'Z'
        with self.assertRaises(ValueError):
            resources.parse_stat('123 (gone) ' + ' '.join(fields), 100, 4096)

    def test_percent_is_one_core_and_failure_is_not_measurement_failure(self):
        samples = [{'monotonic_seconds': 10, 'cpu_seconds': 2, 'rss_mib': 201, 'start_ticks': 9},
                   {'monotonic_seconds': 40, 'cpu_seconds': 8, 'rss_mib': 210, 'start_ticks': 9}]
        result = resources.summarize(samples, 10)
        self.assertEqual(result['cpu_percent_one_core'], 20)
        self.assertEqual(result['cpu_target'], 'FAIL')
        self.assertEqual(result['rss_target'], 'FAIL')
        samples[-1]['start_ticks'] = 10
        with self.assertRaises(ValueError):
            resources.summarize(samples, 10)

    def test_real_short_measurement_reaps_child_and_writes_evidence(self):
        self.fixture('import time\ntime.sleep(30)\n')
        result = resources.measure(self.binary, self.folder, 'paused-full', .05, .1, .02)
        self.assertEqual(result['status'], 'MEASURED')
        self.assertGreaterEqual(result['measurement']['seconds'], .1)
        self.assertTrue(result['child_reaped'])
        self.assertEqual(json.loads((self.folder / 'paused-full.json').read_text())['pid'], result['pid'])
        with self.assertRaises(ProcessLookupError):
            os.kill(result['pid'], 0)

    def test_early_exit_is_not_a_zero_cpu_pass(self):
        self.fixture('raise SystemExit(7)\n')
        result = resources.measure(self.binary, self.folder, 'paused-full', .1, .1, .02)
        self.assertEqual(result['status'], 'NOT_TESTED')
        self.assertNotIn('measurement', result)
        self.assertTrue(result['child_reaped'])

    def test_exit_during_sampling_retains_partial_evidence_but_does_not_pass(self):
        self.fixture('import time\ntime.sleep(30)\n')
        real_sample = resources.sample
        def first_sample_then_exit(process):
            value = real_sample(process)
            process.terminate()
            process.wait(timeout=2)
            return value
        with patch.object(resources, 'sample', side_effect=first_sample_then_exit):
            result = resources.measure(self.binary, self.folder, 'moving-full', .05, .3, .02)
        self.assertEqual(result['status'], 'NOT_TESTED')
        self.assertEqual(len(result['samples']), 1)
        self.assertNotIn('measurement', result)
        self.assertTrue(result['child_reaped'])

    def test_window_setup_timeout_is_not_successful_warmup(self):
        import subprocess
        self.fixture('import time\ntime.sleep(30)\n')
        with patch.object(resources, 'floating_size', side_effect=subprocess.TimeoutExpired('hyprctl', 2)):
            result = resources.measure(self.binary, self.folder, 'paused-full', .1, .1, .02, True)
        self.assertEqual(result['status'], 'NOT_TESTED')
        self.assertEqual(result['samples'], [])
        self.assertTrue(result['child_reaped'])

    def test_keyboard_interrupt_still_cleans_up(self):
        self.fixture('import time\ntime.sleep(30)\n')
        with patch.object(resources, 'sample', side_effect=KeyboardInterrupt):
            with self.assertRaises(KeyboardInterrupt):
                resources.measure(self.binary, self.folder, 'paused-full', .05, .1, .02)
        result = json.loads((self.folder / 'paused-full.json').read_text())
        self.assertTrue(result['child_reaped'])
        self.assertEqual(result['status'], 'NOT_TESTED')

    def test_existing_log_refused_and_not_overwritten(self):
        self.fixture('raise SystemExit(0)\n')
        log = self.folder / 'paused-full.log'
        log.write_text('original')
        with self.assertRaises(FileExistsError):
            resources.measure(self.binary, self.folder, 'paused-full', .05, .1, .02)
        self.assertEqual(log.read_text(), 'original')

    def test_nonfinite_and_unbounded_duration_rejected(self):
        for duration in [float('nan'), float('inf'), -1, 121]:
            with self.assertRaises(ValueError):
                resources.measure(self.binary, self.folder, 'paused-full', 5, duration)


class WindowTests(unittest.TestCase):
    class Process:
        pid = 123
        def poll(self):
            return None

    def test_only_owned_mapped_window_is_selected_without_titles(self):
        clients = [{'pid': 5, 'mapped': True, 'title': 'private'},
                   {'pid': 123, 'mapped': True, 'size': [1120, 720], 'floating': True, 'title': 'preview'}]
        with patch.object(native_window, 'hypr', return_value=json.dumps(clients)):
            result = native_window.owned_window(self.Process())
        self.assertEqual(result['pid'], 123)
        self.assertNotIn('title', result)

    def test_float_dispatch_is_pid_scoped_and_confirmed(self):
        before = {'size': [931, 987], 'floating': False}
        after = {'size': [1120, 720], 'floating': True}
        with patch.object(native_window, 'owned_window', side_effect=[before, after]), \
             patch.object(native_window, 'hypr', return_value='ok') as dispatch:
            result = native_window.floating_size(self.Process(), [1120, 720])
        script = dispatch.call_args.args[0][1]
        self.assertEqual(script.count('window="pid:123"'), 2)
        self.assertNotIn('activewindow', script)
        self.assertEqual(result['after']['size'], [1120, 720])

    def test_multiple_owned_windows_are_rejected(self):
        with patch.object(native_window, 'hypr', return_value=json.dumps([{'pid': 123, 'mapped': True}] * 2)):
            with self.assertRaises(RuntimeError):
                native_window.owned_window(self.Process())


if __name__ == '__main__':
    unittest.main()
