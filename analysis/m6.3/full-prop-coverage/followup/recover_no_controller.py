import sys
from pathlib import Path
sys.path.insert(0,str(Path.cwd()/'tools'))
import run_m63_full_prop_ghidra as r
r.BASE=Path.cwd()/'analysis/m6.3/full-prop-coverage/followup/native-no-controller'
r.SEEDS=['0x6722c0','0x6778f0','0x672840','0x681340','0x681540']
r.main()
