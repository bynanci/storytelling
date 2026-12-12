# SPDX-License-Identifier: MIT
"""Exercise the optional comparison tool using synthetic CLI output only."""

import unittest

if __package__:
    from . import check_draft_time_fractions as checker
else:
    import check_draft_time_fractions as checker


class OutputChecks(unittest.TestCase):
    def test_duplicate_keys_do_not_hide_invalid_revisions(self):
        for data in (
            b'{"schema_version":true,"schema_version":1}',
            br'{"refs":[{"revision":true,"revisi\u006fn":1}]}',
            b'{"error":{"code":"wrong","code":"draft_time.overflow"}}',
        ):
            with self.subTest(data=data), self.assertRaises(ValueError):
                checker.decode_output(data)

    def test_distinct_rows_may_repeat_keys(self):
        self.assertEqual(
            checker.decode_output(b'{"refs":[{"id":"a"},{"id":"b"}]}'),
            {"refs": [{"id": "a"}, {"id": "b"}]},
        )


if __name__ == "__main__":
    unittest.main()
