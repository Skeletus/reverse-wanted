/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_ff868a09d8d349afcbd02e4231666effe49bf6cc12a7021e3ced5d9762e9e0c2
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_0065fd30 at 0x65fd30
 * Full response: ../rea/025-resource-function.json
 */

void FUN_0065fd30(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,
                 undefined4 param_5)

{
  undefined4 *puVar1;
  int iVar2;
  undefined4 *puVar3;
  void *local_c;
  undefined1 *puStack_8;
  undefined4 local_4;
  
  local_4 = 0xffffffff;
  puStack_8 = &LAB_0087a15b;
  local_c = ExceptionList;
  ExceptionList = &local_c;
  iVar2 = FUN_00466340(DAT_00925878);
  local_4 = 0;
  if (iVar2 == 0) {
    puVar3 = (undefined4 *)0x0;
  }
  else {
    puVar3 = (undefined4 *)FUN_0065fca0(param_1,param_2,param_3,param_4,param_5);
  }
  *DAT_009259a8 = puVar3;
  puVar1 = puVar3;
  puVar3[1] = DAT_009259a8;
  DAT_009259a8 = puVar1;
  *puVar3 = &DAT_009259a4;
  ExceptionList = local_c;
  return;
}

