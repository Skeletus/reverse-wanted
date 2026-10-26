/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_70890c65eae0c855d2bc0bbfdd9e03ea35c78c65decb43ff168429735840db81
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_006b6d30 at 0x6b6d30
 * Full response: ..\rea\011-analyze-6b6d30.json
 */

undefined4 FUN_006b6d30(undefined4 param_1)

{
  int iVar1;
  undefined4 uVar2;
  void *local_c;
  undefined1 *puStack_8;
  undefined4 local_4;
  
  local_4 = 0xffffffff;
  puStack_8 = &LAB_0087d982;
  local_c = ExceptionList;
  ExceptionList = &local_c;
  iVar1 = FUN_005d29d0(0x1ac,0);
  local_4 = 0;
  if (iVar1 != 0) {
    uVar2 = FUN_006b37b0(param_1);
    ExceptionList = local_c;
    return uVar2;
  }
  ExceptionList = local_c;
  return 0;
}

