/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_4009e7569415009dfa96be1a5bcc00cefbadc9875fe94c005a7defb548019bc9
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_006b1bb0 at 0x6b1bb0
 * Full response: ..\rea\014-analyze-6b1bb0.json
 */

void FUN_006b1bb0(undefined4 param_1)

{
  undefined4 uVar1;
  undefined4 *in_ECX;
  void *local_c;
  undefined1 *puStack_8;
  undefined4 local_4;
  
  local_4 = 0xffffffff;
  puStack_8 = &LAB_0087d1be;
  local_c = ExceptionList;
  ExceptionList = &local_c;
  FUN_006b1a20(param_1);
  in_ECX[0x24] = &PTR___purecall_00890d38;
  in_ECX[0x25] = &PTR___purecall_008a94b0;
  local_4 = 0;
  *in_ECX = &PTR_FUN_008abb48;
  in_ECX[2] = &PTR_LAB_008abb40;
  in_ECX[0x13] = &PTR_LAB_008abac8;
  in_ECX[0x24] = &PTR_LAB_008abac4;
  in_ECX[0x25] = &PTR_LAB_008abac0;
  uVar1 = FUN_006a58e0(in_ECX[0xd],0);
  FUN_006a53d0(uVar1);
  local_4._0_1_ = 1;
  uVar1 = FUN_006a59c0(in_ECX[0xd],0);
  FUN_006a54b0(uVar1);
  local_4._0_1_ = 2;
  uVar1 = FUN_006a5800(in_ECX[0xd],0);
  FUN_006a5440(uVar1);
  local_4._0_1_ = 3;
  uVar1 = FUN_006a5aa0(in_ECX[0xd],0);
  FUN_006a5590(uVar1);
  in_ECX[0x3a] = 0;
  in_ECX[0x3b] = 0;
  in_ECX[0x3e] = 0;
  in_ECX[0x3f] = 0;
  in_ECX[0x40] = 0;
  in_ECX[0x41] = 0;
  in_ECX[0x42] = 0;
  local_4._0_1_ = 4;
  in_ECX[0x43] = 0;
  in_ECX[0x44] = 0;
  in_ECX[0x45] = 0x3f800000;
  in_ECX[0x46] = 0;
  FUN_0069d900();
  local_4 = CONCAT31(local_4._1_3_,5);
  in_ECX[0x11] = 0;
  uVar1 = FUN_005d59f0(&LAB_004039f0);
  in_ECX[0x3a] = uVar1;
  uVar1 = FUN_005d59f0(&LAB_004039c0);
  in_ECX[0x3b] = uVar1;
  uVar1 = FUN_005d59f0(&LAB_00404010);
  in_ECX[0x3c] = uVar1;
  uVar1 = FUN_005d59f0(&LAB_00403770);
  in_ECX[0x3d] = uVar1;
  FUN_006fbea0(in_ECX + 0x24,in_ECX[0xd],"SuspensionRacer");
  in_ECX[0x6d] = 0;
  in_ECX[0x6e] = 0;
  in_ECX[0x6f] = 0;
  in_ECX[0x70] = 0;
  FUN_0069e290();
  ExceptionList = local_c;
  return;
}

