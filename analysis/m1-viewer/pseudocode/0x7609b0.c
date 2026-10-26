/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_e65eddedf80ef9ca2a343d56ae8243500cfd38a7ff301117d25771bdab386b8d
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_007609b0 at 0x7609b0
 * Full response: ..\rea\046-fecarsetup.json
 */

void FUN_007609b0(undefined4 *param_1)

{
  void *pvVar1;
  undefined4 uVar2;
  int in_ECX;
  int iVar3;
  undefined4 *puVar4;
  void *local_c;
  undefined1 *puStack_8;
  undefined4 local_4;
  
  local_4 = 0xffffffff;
  puStack_8 = &LAB_00881784;
  local_c = ExceptionList;
  iVar3 = *(int *)(in_ECX + 0x318);
  ExceptionList = &local_c;
  if (iVar3 != 0) {
    ExceptionList = &local_c;
    FUN_007556c0();
    thunk_FUN_007c7250(iVar3);
    *(undefined4 *)(in_ECX + 0x318) = 0;
  }
  if (param_1 != (undefined4 *)0x0) {
    puVar4 = (undefined4 *)(in_ECX + 8);
    for (iVar3 = 0xc4; iVar3 != 0; iVar3 = iVar3 + -1) {
      *puVar4 = *param_1;
      param_1 = param_1 + 1;
      puVar4 = puVar4 + 1;
    }
    pvVar1 = _malloc(0x17e0);
    local_4 = 0;
    if (pvVar1 == (void *)0x0) {
      uVar2 = 0;
    }
    else {
      uVar2 = FUN_0075f5d0((undefined4 *)(in_ECX + 8));
    }
    *(undefined4 *)(in_ECX + 0x318) = uVar2;
  }
  ExceptionList = local_c;
  return;
}

