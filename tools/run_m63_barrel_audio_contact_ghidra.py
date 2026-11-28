"""Read-only EffectsSmackable contact observer exports."""
import run_m63_full_prop_ghidra as runner
runner.BASE = runner.ROOT / 'analysis/m6.3/full-prop-coverage/barrel-audio/native-contact'
runner.SEEDS = ['0x6a83b0', '0x69baf0', '0x69b8a0', '0x68a2d0', '0x6f4430']
if __name__ == '__main__':
    runner.main()
