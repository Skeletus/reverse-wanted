"""Synthetic trace checks; no graphics device or original game required."""
import io
from unittest.mock import patch
import unittest
from pathlib import Path
from summarize_m5_profile import overlapping_spans, percentile, read_trace, summarize


def row(name, timestamp, duration=0, detail='', thread='main'):
    return {'name': name, 'timestamp_us': timestamp, 'duration_us': duration,
            'detail': detail, 'thread': thread}


def metadata():
    return {'path': 'synthetic.csv', 'unix_epoch_us': 123, 'comments': [], 'invalid_records': 0}


class ProfileSummaryTests(unittest.TestCase):
    def test_nearest_rank_percentiles_and_empty_samples(self):
        self.assertIsNone(percentile([], .99))
        self.assertEqual(percentile([4, 1, 3, 2], .5), 2)
        self.assertEqual(percentile(list(range(1, 101)), .95), 95)
        self.assertEqual(percentile(list(range(1, 101)), .99), 99)

    def test_overlap_excludes_touching_endpoints_and_reports_clipping(self):
        rows = [row('before', 0, 10), row('cross', 5, 20),
                row('inside', 12, 5), row('after', 30, 5)]
        spans = overlapping_spans(rows, 10, 30)
        self.assertEqual([span['name'] for span in spans], ['cross', 'inside'])
        self.assertEqual(spans[0]['overlap_ms'], .015)
        self.assertEqual(spans[0]['duration_ms'], .020)
        self.assertEqual(spans[0]['offset_from_interval_start_ms'], -.005)

    def test_cpu_stall_includes_active_context_and_overlapping_worker(self):
        rows = [row('old.unrelated', 1, 1000),
                row('drive.context', 150000, detail='active=[141]'),
                row('stream.load.begin', 130000, detail='sector=142'),
                row('worker.load', 140000, 40000, thread='loader'),
                row('render.upload_chunk', 170000, 25000),
                row('frame', 200000, detail='cpu_ms=100;gap_ms=10;steps=1;dropped_ms=0'),
                row('stall', 200001, detail='cpu_ms=100;gap_ms=10;steps=1'),
                row('profile.dropped_records', 200002, detail='0')]
        result = summarize([(rows, metadata())])
        stall = result['stalls'][0]
        self.assertTrue(result['complete'])
        self.assertEqual(stall['classification'], 'long_cpu_frame')
        self.assertEqual(stall['cpu_frame_interval_us'], [100000, 200000])
        self.assertEqual(stall['nearest_drive_context']['detail'], 'active=[141]')
        self.assertEqual(stall['overlapping_spans'][0]['thread'], 'loader')
        self.assertNotIn('old.unrelated', [span['name'] for span in stall['overlapping_spans']])
        self.assertEqual(stall['nearby_stream_events'][0]['detail'], 'sector=142')

    def test_gap_only_does_not_blame_current_frame(self):
        rows = [row('previous.slow_work', 100000, 90000),
                row('current.render', 290000, 9000),
                row('frame', 300000, detail='cpu_ms=10;gap_ms=200;steps=12;dropped_ms=100'),
                row('stall', 300001, detail='cpu_ms=10;gap_ms=200;steps=12'),
                row('profile.dropped_records', 300002, detail='0')]
        result = summarize([(rows, metadata())])
        stall = result['stalls'][0]
        self.assertEqual(stall['classification'], 'preceding_gap_only')
        self.assertEqual(stall['overlapping_spans'], [])
        self.assertEqual(stall['preceding_gap_spans'][0]['name'], 'previous.slow_work')
        self.assertEqual(result['dropped_fixed_time_ms'], 100)

    def test_missing_shutdown_or_dropped_records_marks_trace_incomplete(self):
        self.assertFalse(summarize([([], metadata())])['complete'])
        result = summarize([([row('profile.dropped_records', 1, detail='7')], metadata())])
        self.assertFalse(result['complete'])
        self.assertEqual(result['sources'][0]['dropped_records'], 7)

    def test_csv_epoch_and_truncated_tail_are_preserved(self):
        content = ('# unix_epoch_us=123456; wall time\n'
                   'timestamp_us,thread,name,duration_us,detail\n'
                   '1,main,profile.dropped_records,0,0\n'
                   'unfinished\n')
        with patch.object(Path, 'open', return_value=io.StringIO(content)):
            rows, info = read_trace(Path('synthetic.csv'))
        self.assertEqual(info['unix_epoch_us'], 123456)
        self.assertEqual(info['invalid_records'], 1)
        self.assertFalse(summarize([(rows, info)])['complete'])



if __name__ == '__main__':
    unittest.main()
