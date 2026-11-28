import sys
from pathlib import Path
sys.path.insert(0,str(Path.cwd()/'tools'))
import run_m63_full_prop_ghidra as r
r.BASE=Path.cwd()/'analysis/m6.3/full-prop-coverage/followup/native-no-controller-2'
r.SEEDS=['0x6725f0','0x6fc820','0x6f26f0','0x6e9f20','0x6f2650','0x66b520']
r.main()
