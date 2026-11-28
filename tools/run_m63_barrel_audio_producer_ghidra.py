"""Read-only collision notification producer and scalar leaf exports."""
import run_m63_full_prop_ghidra as runner
runner.BASE = runner.ROOT / 'analysis/m6.3/full-prop-coverage/barrel-audio/native-producer'
runner.SEEDS = ['0x488650', '0x68a540', '0x487310', '0x698270']
if __name__ == '__main__':
    runner.main()
