"""Bounded EffectsSmackable collision-audio consumer exports; original read-only."""
import run_m63_full_prop_ghidra as runner

runner.BASE = runner.ROOT / 'analysis/m6.3/full-prop-coverage/barrel-audio/native'
runner.SEEDS = ['0x8881e0', '0x6a82f0', '0x69b900', '0x6a7820', '0x6a7bd0',
                '0x6a7d90', '0x6a7df0', '0x6a7d30']
if __name__ == '__main__':
    runner.main()
