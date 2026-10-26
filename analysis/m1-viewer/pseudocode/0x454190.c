/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_9bfba5e7b605b2b39b47c6540d7ac29031993a8278765db25c0bc913cb20f8ef
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00454190 at 0x454190
 * Full response: ..\rea\055-vltfieldarray.json
 */

int FUN_00454190(int param_1,undefined4 param_2)

{
  byte bVar1;
  int iVar2;
  
  iVar2 = FUN_00454030(param_1,&param_1);
  if (iVar2 == 0) {
    return 0;
  }
  bVar1 = *(byte *)(iVar2 + 0xb);
  if ((bVar1 & 2) != 0) {
    if ((bVar1 & 0x10) != 0) {
      iVar2 = FUN_00453890(param_2);
      return iVar2;
    }
    iVar2 = FUN_00453890(param_2);
    return iVar2;
  }
  if ((bVar1 & 0x20) != 0) {
    return iVar2 + 4;
  }
  if ((bVar1 & 0x10) != 0) {
    return *(int *)(param_1 + 0x18) + *(int *)(iVar2 + 4);
  }
  return *(int *)(iVar2 + 4);
}

