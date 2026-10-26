/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_d0647f3385c5791fcd47f7b2a1d1fdd292338e915a5d40ad903bcf72cdb01b24
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_0066c8a0 at 0x66c8a0
 * Full response: ..\rea\016-analyze-66c8a0.json
 */

int FUN_0066c8a0(void)

{
  int iVar1;
  uint uVar2;
  int iVar3;
  void *local_c;
  undefined1 *puStack_8;
  undefined4 local_4;
  
  local_4 = 0xffffffff;
  puStack_8 = &LAB_0087a768;
  local_c = ExceptionList;
  iVar3 = 0;
  ExceptionList = &local_c;
  iVar1 = FUN_00454810(0x7a7a3e5,0);
  if (iVar1 == 0) {
    iVar1 = FUN_006269b0(0xc);
  }
  FUN_004ab5d0(iVar1,0,0);
  local_4 = 0;
  uVar2 = FUN_00452940();
  if (2 < uVar2) {
    iVar3 = uVar2 - 2;
  }
  local_4 = 0xffffffff;
  FUN_0045a430();
  ExceptionList = local_c;
  return iVar3;
}

