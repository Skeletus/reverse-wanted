"""Analytical and invalid-capture tests for M5 measurement tooling."""
import math
import io
import unittest
from pathlib import Path
from unittest.mock import patch
from compare_handling import load, metrics, paired


def row(t, speed=0., z=0., **extra):
    return dict(time_s=t, x_m=0., y_m=0., z_m=z, yaw_rad=0.,
                speed_mps=speed, steering_rad=0., throttle=0., brake=0.,
                steer=0., handbrake=0., collision=0., boundary=0., **extra)


class Measurements(unittest.TestCase):
    def test_acceleration_interpolates_threshold(self):
        result = metrics([row(0), row(10, 100. / 3.6, -100)])
        self.assertAlmostEqual(result['zero_to_60_kmh_s'], 6.)
        self.assertAlmostEqual(result['zero_to_100_kmh_s'], 10.)

    def test_braking_measures_path_until_stop(self):
        rows = [row(0, 10), row(1, 5, -7.5), row(2, 0, -10)]
        for r in rows: r['brake'] = 1.
        result = metrics(rows)
        self.assertEqual(result['stop_distance_m'], 10.)
        self.assertEqual(result['stop_time_s'], 2.)

    def test_constant_radius_and_wrapped_yaw(self):
        rows = []
        for i in range(501):
            t = i / 100
            r = row(t, 10)
            r.update(x_m=10 * (math.cos(t) - 1), z_m=-10 * math.sin(t),
                     yaw_rad=math.remainder(t, math.tau))
            rows.append(r)
        result = metrics(rows)
        self.assertAlmostEqual(result['mean_path_radius_after_3s_m'], 10., places=3)
        self.assertLess(result['mean_abs_path_slip_angle_rad'], 1e-10)

    def test_paired_rejects_different_inputs_and_times(self):
        reference = [row(0), row(1)]
        candidate = [r.copy() for r in reference]
        self.assertEqual(paired(reference, candidate)['speed_mps_rmse'], 0.)
        candidate[1]['steer'] = 1.
        with self.assertRaises(ValueError): paired(reference, candidate)
        candidate[1]['steer'] = 0.
        candidate[1]['time_s'] = 2.
        with self.assertRaises(ValueError): paired(reference, candidate)

    def test_rejects_bad_capture(self):
        import csv
        for mutation in ('collision', 'boundary', 'time_s', 'speed_mps'):
            rows = [row(0), row(1)]
            rows[1][mutation] = float('nan') if mutation == 'speed_mps' else (0. if mutation == 'time_s' else 1.)
            stream = io.StringIO()
            writer = csv.DictWriter(stream, fieldnames=rows[0].keys())
            writer.writeheader(); writer.writerows(rows)
            stream.seek(0)
            with patch.object(Path, 'open', return_value=stream):
                with self.assertRaises(ValueError): load('capture.csv')


if __name__ == '__main__': unittest.main()
