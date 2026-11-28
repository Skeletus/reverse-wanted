"""Read-only explicit-seed repeat of the barrel marker guards."""
import runpy
from pathlib import Path
root=Path(__file__).resolve().parents[4]
ns=runpy.run_path(str(root/'tools/run_m63_full_prop_ghidra.py'))
ns['main'].__globals__['BASE']=Path(__file__).resolve().parent
ns['main'].__globals__['SEEDS']=['0x66b670','0x66b020','0x672760','0x6727d0','0x677540']
ns['main']()
