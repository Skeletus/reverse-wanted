/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_b6850d1e4ac286b413cfab921dfa7fa495c74db1c6f0a194b982b2394cf5e18e
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00460bf0 at 0x460bf0
 * Full response: ..\rea\011-hash.json
 */

int FUN_00460bf0(byte *param_1)

{
  byte *pbVar1;
  byte bVar2;
  int iVar3;
  
  iVar3 = -1;
  bVar2 = *param_1;
  while (bVar2 != 0) {
    iVar3 = iVar3 * 0x21 + (uint)bVar2;
    pbVar1 = param_1 + 1;
    param_1 = param_1 + 1;
    bVar2 = *pbVar1;
  }
  return iVar3;
}

