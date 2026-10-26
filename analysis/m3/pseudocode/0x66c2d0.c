/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_705c3c708107ae5b6d92508b47499738d3d2635d1f8a96661cfa4dbd3ed69019
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_0066c2d0 at 0x66c2d0
 * Full response: ..\rea\015-analyze-66c2d0.json
 */

float10 FUN_0066c2d0(undefined4 param_1,undefined4 param_2,undefined4 param_3)

{
  int iVar1;
  float10 fVar2;
  undefined1 local_34 [20];
  undefined1 local_20 [20];
  void *local_c;
  undefined1 *puStack_8;
  int local_4;
  
  local_4 = 0xffffffff;
  puStack_8 = &LAB_0087a700;
  local_c = ExceptionList;
  ExceptionList = &local_c;
  iVar1 = FUN_00454810(0xf1f5fbc7,0);
  if (iVar1 == 0) {
    iVar1 = FUN_006269b0(0xc);
  }
  FUN_004ab2c0(iVar1,0,0);
  local_4 = 0;
  iVar1 = FUN_00454810(0xc92a0142,0);
  if (iVar1 == 0) {
    iVar1 = FUN_006269b0(0xc);
  }
  FUN_0066b970(iVar1,0,0);
  local_4._0_1_ = 1;
  fVar2 = (float10)FUN_0066c180(local_20,local_34,param_2,param_3);
  local_4 = (uint)local_4._1_3_ << 8;
  FUN_0045a430();
  local_4 = 0xffffffff;
  FUN_0045a430();
  ExceptionList = local_c;
  return (float10)(float)fVar2;
}

