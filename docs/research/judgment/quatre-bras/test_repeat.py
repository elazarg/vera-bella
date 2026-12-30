import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

repeat = runpy.run_path(str(Path(__file__).with_name('repeat.py')))


class RepeatTest(unittest.TestCase):
    def test_observer_selection(self):
        jobs = list(repeat['plan']())
        self.assertEqual(len(jobs), 16)
        observed = [(flags, files) for arm, flags, files, _ in jobs if arm == 'default']
        self.assertEqual(len(observed), 4)
        self.assertEqual([files[0] for flags, files in observed if '--motion-of' in flags],
                         ['quatre-bras-1815-69th.1.json'])
        self.assertTrue(all('69th' in files[0] or '.1.' in files[0] for _, files in observed))

    @patch.dict(os.environ, RB_DOCTRINE_ON='old', RB_DOCTRINE_OFF='old', RB_WIP='1')
    def test_only_completed_intact_outputs_with_the_same_inputs_are_reused(self):
        with tempfile.TemporaryDirectory(prefix='Two trials ') as tmp:
            root = Path(tmp)
            targets = ['trial.json', 'replay.json']
            script = root / 'observer.py'
            script.write_text("""import json, os, sys
from pathlib import Path
assert not any(key in os.environ for key in ('RB_DOCTRINE_OFF', 'RB_WIP'))
print(json.dumps([os.getenv('RB_THREADS'),os.getenv('RB_DOCTRINE_ON')]))
Path(sys.argv[-1]).write_text('complete')
sys.exit(int(sys.argv[1]))
""")
            def call(arm='default', input_id=1, code=0, expected=None):
                return repeat['record'](sys.executable, root, {'version':input_id},
                                        arm, [str(script),str(code)], targets, expected)
            self.assertEqual(call(), 'recorded')
            self.assertEqual(call(), 'verified')
            self.assertEqual(json.loads((root / 'default/trial.json').read_bytes()), ['1', None])
            (root / 'default/replay.json').write_text('partial')
            self.assertEqual(call(), 'recorded')
            self.assertEqual(call(input_id=2), 'recorded')
            with self.assertRaises(subprocess.CalledProcessError):
                call(code=1)
            self.assertEqual(call(input_id=2), 'verified')
            with self.assertRaisesRegex(ValueError, 'original packet'):
                call(arm='parent', expected=['wrong', 'wrong'])
            self.assertFalse(any((root / 'parent').iterdir()))


if __name__ == '__main__':
    unittest.main()
