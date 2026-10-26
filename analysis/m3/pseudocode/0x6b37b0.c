/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_75d8a0830334ac11d3b3267acaef4a6db138f670e486674fdeaa6213f9e4e761
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_006b37b0 at 0x6b37b0
 * Full response: ..\rea\013-analyze-6b37b0.json
 */

void FUN_006b37b0(int param_1)

{
  undefined4 *puVar1;
  undefined4 *puVar2;
  undefined4 uVar3;
  undefined4 *in_ECX;
  int iVar4;
  void *local_c;
  undefined1 *puStack_8;
  undefined4 local_4;
  
  local_4 = 0xffffffff;
  puStack_8 = &LAB_0087d3c0;
  local_c = ExceptionList;
  ExceptionList = &local_c;
  FUN_00677480(param_1,0);
  local_4 = 0;
  if (*(int *)(param_1 + 4) == 0) {
    iVar4 = 0;
  }
  else {
    iVar4 = *(int *)(param_1 + 4) + 0x10;
  }
  puVar1 = in_ECX + 0x13;
  *puVar1 = &PTR_FUN_00890970;
  in_ECX[0x14] = iVar4;
  FUN_005d7930(&LAB_00404010,puVar1);
  *puVar1 = &PTR_FUN_008aaedc;
  local_4._0_1_ = 1;
  if (*(int *)(param_1 + 4) == 0) {
    iVar4 = 0;
  }
  else {
    iVar4 = *(int *)(param_1 + 4) + 0x10;
  }
  puVar1 = in_ECX + 0x15;
  *puVar1 = &PTR_FUN_00890970;
  in_ECX[0x16] = iVar4;
  FUN_005d7930(&LAB_00404020,puVar1);
  *puVar1 = &PTR_FUN_008aaf30;
  in_ECX[0x17] = &PTR___purecall_008a94b0;
  local_4._0_1_ = 2;
  if (*(int *)(param_1 + 4) == 0) {
    iVar4 = 0;
  }
  else {
    iVar4 = *(int *)(param_1 + 4) + 0x10;
  }
  puVar1 = in_ECX + 0x18;
  *puVar1 = &PTR_FUN_00890970;
  in_ECX[0x19] = iVar4;
  FUN_005d7930(&LAB_0068a910,puVar1);
  *puVar1 = &PTR_FUN_008aaf1c;
  local_4._0_1_ = 3;
  if (*(int *)(param_1 + 4) == 0) {
    iVar4 = 0;
  }
  else {
    iVar4 = *(int *)(param_1 + 4) + 0x10;
  }
  puVar1 = in_ECX + 0x1a;
  *puVar1 = &PTR_FUN_00890970;
  in_ECX[0x1b] = iVar4;
  FUN_005d7930(&LAB_0068a8a0,puVar1);
  *puVar1 = &PTR_FUN_008aaf14;
  local_4._0_1_ = 4;
  if (*(int *)(param_1 + 4) == 0) {
    iVar4 = 0;
  }
  else {
    iVar4 = *(int *)(param_1 + 4) + 0x10;
  }
  puVar1 = in_ECX + 0x1c;
  *puVar1 = &PTR_FUN_00890970;
  in_ECX[0x1d] = iVar4;
  FUN_005d7930(&LAB_00668390,puVar1);
  *puVar1 = &PTR_FUN_008aaf7c;
  local_4._0_1_ = 5;
  if (*(int *)(param_1 + 4) == 0) {
    iVar4 = 0;
  }
  else {
    iVar4 = *(int *)(param_1 + 4) + 0x10;
  }
  puVar2 = in_ECX + 0x1e;
  *puVar2 = &PTR_FUN_00890970;
  in_ECX[0x1f] = iVar4;
  FUN_005d7930(&LAB_00604250,puVar2);
  *puVar2 = &PTR_FUN_008ab1c8;
  *puVar2 = &PTR_LAB_008ab6a0;
  *puVar1 = &PTR_LAB_008ab6b8;
  local_4._0_1_ = 6;
  *in_ECX = &PTR_FUN_008ab758;
  in_ECX[2] = &PTR_LAB_008ab750;
  in_ECX[0x13] = &PTR_LAB_008ab720;
  in_ECX[0x15] = &PTR_LAB_008ab6e0;
  in_ECX[0x17] = &PTR_LAB_008ab6dc;
  in_ECX[0x18] = &PTR_LAB_008ab6c8;
  in_ECX[0x1a] = &PTR_LAB_008ab6c0;
  in_ECX[0x20] = 0;
  in_ECX[0x21] = 1;
  in_ECX[0x22] = 0;
  in_ECX[0x23] = 0;
  in_ECX[0x24] = 0;
  in_ECX[0x25] = 0;
  in_ECX[0x26] = 0;
  in_ECX[0x3b] = 0;
  in_ECX[0x3c] = 0;
  in_ECX[0x3d] = 0;
  in_ECX[0x3e] = 0x3f800000;
  in_ECX[0x3f] = 0x3f800000;
  in_ECX[0x40] = 0;
  in_ECX[0x41] = 0;
  *(undefined1 *)(in_ECX + 0x42) = 0;
  in_ECX[0x43] = 0;
  in_ECX[0x44] = 0;
  in_ECX[0x45] = 0;
  uVar3 = FUN_006a5b80(in_ECX[0xd],0);
  FUN_006a5670(uVar3);
  local_4._0_1_ = 7;
  uVar3 = FUN_006a5c60(in_ECX[0xd],0);
  FUN_006a5600(uVar3);
  local_4._0_1_ = 8;
  uVar3 = FUN_006a5d40(in_ECX[0xd],0);
  FUN_006a5520(uVar3);
  local_4._0_1_ = 9;
  uVar3 = FUN_006a5aa0(in_ECX[0xd],0);
  FUN_006a5590(uVar3);
  local_4._0_1_ = 10;
  uVar3 = FUN_006a58e0(in_ECX[0xd],0);
  FUN_006a53d0(uVar3);
  in_ECX[0x60] = 0;
  in_ECX[0x61] = 0;
  in_ECX[0x62] = 0;
  in_ECX[99] = 0;
  in_ECX[100] = 0;
  in_ECX[0x65] = 0;
  in_ECX[0x66] = 0;
  in_ECX[0x67] = 0;
  in_ECX[0x68] = 0;
  *(undefined1 *)(in_ECX + 0x69) = 0;
  in_ECX[0x6a] = 0;
  in_ECX[0x11] = 0;
  local_4 = CONCAT31(local_4._1_3_,0xb);
  uVar3 = FUN_005d59f0(&LAB_00403f90);
  in_ECX[0x44] = uVar3;
  uVar3 = FUN_005d59f0(&LAB_00404040);
  in_ECX[0x45] = uVar3;
  uVar3 = FUN_005d59f0(&LAB_00405240);
  in_ECX[0x46] = uVar3;
  FUN_006a0760();
  if (*(float *)(in_ECX[0x49] + 0x10) <= 0.0) {
    in_ECX[0x3e] = 0;
  }
  else {
    in_ECX[0x3e] = 0x3f800000;
  }
  FUN_00691ed0();
  ExceptionList = local_c;
  return;
}

