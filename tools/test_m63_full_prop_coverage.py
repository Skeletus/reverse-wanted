"""Coverage integrity failures must not be hidden by successful mesh decoding."""
import copy
import struct
import unittest
from unittest.mock import patch
from pathlib import Path
from m63_full_prop_coverage import resolve_collision_tables, scenery_handles, verify_reports, verify_runtime_registration


class CoverageIntegrityTests(unittest.TestCase):
    def setUp(self):
        self.inventory = {'archetypes': [
            {'archetype_id': 'a', 'original_placement_count': 1},
            {'archetype_id': 'unplaced', 'original_placement_count': 0}]}
        self.placements = {
            'placements': [{'placement_id': 'p', 'archetype_id': 'a',
                            'coverage': {'render_ready': True, 'rendered': None,
                                         'physically_implemented': None}}],
            'physical_registrations': [{'scenery_join': {
                'status': 'exact handle-table identity', 'placement_id': 'p'}}]}

    def test_duplicate_resource_precedence_depends_on_table_residency(self):
        child = struct.pack('<II', 0x3b901, 8) + bytes(8)
        table = struct.pack('<II', 0x8003b900, len(child) * 2) + child * 2
        with patch.object(Path, 'read_bytes', return_value=table * 2):
            path = Path('original')
            rows = [dict(source='test.bun', key=key, chunk_offset=pos)
                    for pos, key in ((24, 'a'), (8, 'a'), (48, 'b'), (64, 'c'))]
            resolve_collision_tables(path, rows)
            self.assertEqual([r['selected_in_registry'] for r in rows], [False, True, True, True])
            rows[-1]['key'] = 'a'
            resolve_collision_tables(path, rows)
            self.assertEqual([r['selected_in_registry'] for r in rows], [None, None, True, None])

    def test_unknown_behavior_survives_successful_geometry_decode(self):
        before = copy.deepcopy(self.placements)
        self.assertEqual(verify_reports(self.inventory, self.placements)['integrity'], 'passed')
        self.assertEqual(self.placements, before)

    def test_omitted_placement_fails_conservation(self):
        self.placements['placements'].clear()
        with self.assertRaisesRegex(ValueError, 'conservation'):
            verify_reports(self.inventory, self.placements)

    def test_dangling_registration_is_not_counted_as_placed(self):
        self.placements['physical_registrations'][0]['scenery_join']['placement_id'] = 'absent'
        with self.assertRaisesRegex(ValueError, 'absent placement'):
            verify_reports(self.inventory, self.placements)

    def test_duplicate_placement_cannot_inflate_coverage(self):
        self.placements['placements'].append(copy.deepcopy(self.placements['placements'][0]))
        self.inventory['archetypes'][0]['original_placement_count'] = 2
        with self.assertRaisesRegex(ValueError, 'duplicate placement'):
            verify_reports(self.inventory, self.placements)

    def test_unused_handle_and_ambiguous_scenery_survive_discovery(self):
        payload = struct.pack('<hhBBhhBB', 4, 2, 0, 128, 7, 2, 1, 0)
        track = struct.pack('<II', 0x34108, len(payload)) + payload
        group = struct.pack('<IIIHhIHH', 0, 0, 0xa123, 3, 2, 0, 0, 1)
        track += struct.pack('<II', 0x34109, len(group)) + group
        rows = [dict(scene_id=s, placement_ordinal=2, placement_id=p)
                for s, p in [(4, 'a'), (7, 'b'), (7, 'c')]]
        handles, groups = scenery_handles(track, rows, [dict(scenery_handle=0, row_offset=13)])
        self.assertEqual(handles[0]['registration_offsets'], [13])
        self.assertEqual(handles[1]['registration_offsets'], [])
        self.assertEqual(handles[1]['placement_candidates'], ['b', 'c'])
        self.assertEqual(handles[1]['source_offset'], 14)
        self.assertEqual(groups[0]['key'], '0x0000a123')
        self.assertEqual(handles[1]['group_offsets'], [groups[0]['source_offset']])

    def test_unreadable_group_cannot_mark_a_handle_as_event_controlled(self):
        handle = struct.pack('<IIhhBB', 0x34108, 6, 42, 11, 0, 128)
        payload = struct.pack('<IIIHhIHH', 0, 0, 0xdead, 9, 1, 0, 2, 0)
        group = struct.pack('<II', 0x34109, len(payload)) + payload
        with self.assertRaisesRegex(ValueError, 'absent handle'):
            scenery_handles(handle + group, [], [])

    def test_reused_collision_pair_cannot_validate_another_placement(self):
        original = dict(scenery_handle=2, ordinal=3, row_offset=44,
                        scenery_join=dict(status='exact handle-table identity', scene_id=1,
                                          placement_index=12, model_name='cone', solid_keys='ff 0'),
                        collision_key='34', smackable_key='70')
        runtime = dict(scene_id='1', placement_index='12', scenery_handle='2', registration_index='3',
                       model_name='cone', solid_key='ff', collision_key='34', attribute_key='70')
        verify_runtime_registration(runtime, original)
        for key, value in [('scene_id', '2'), ('placement_index', '13'), ('model_name', 'chair'),
                           ('solid_key', 'aa')]:
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, 'mismatch'):
                verify_runtime_registration({**runtime, key: value}, original)


if __name__ == '__main__':
    unittest.main()
