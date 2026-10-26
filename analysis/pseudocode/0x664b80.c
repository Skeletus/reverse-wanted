/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_68c12e0e492bde817b9512f3019545719df26f948fb9a316bb79106ce27c7652
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00664b80 at 0x664b80
 * Full response: ../rea/016-frontb-function.json
 */

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_00664b80(void)

{
  int iVar1;
  undefined4 uVar2;
  void *local_c;
  undefined1 *puStack_8;
  undefined4 local_4;
  
  local_4 = 0xffffffff;
  puStack_8 = &LAB_0087a35f;
  local_c = ExceptionList;
  DAT_00925e90 = 1;
  ExceptionList = &local_c;
  FUN_00733b00();
  iVar1 = FUN_00627400(0xc);
  local_4 = 0;
  if (iVar1 != 0) {
    FUN_0062d570(0);
  }
  local_4 = 0xffffffff;
  iVar1 = FUN_00516e10(iVar1);
  *(undefined4 *)(iVar1 + 2) = 0;
  *(undefined4 *)(iVar1 + 6) = 0;
  FUN_00663c90();
  FUN_0073a420(0,0);
  FUN_0056b950(1,1,0,0);
  FUN_0065fd30("FRONTEND\\FRONTA.BUN",2,0,0,0);
  FUN_006616f0(0,0);
  if (DAT_00925e70 != 0) {
    DAT_00925e70 = 0;
  }
  DAT_00925e84 = 1;
  _DAT_00925e88 = "GameFlowLoadingFrontEndPart1";
  _DAT_00925e8c = 0;
  iVar1 = FUN_0065fd30("FRONTEND\\FRONTB.LZC",2,9,0,0);
  FUN_006616f0(&LAB_00662c00,0);
  *(undefined4 *)(iVar1 + 0x28) = 0x2007;
  uVar2 = FUN_00461970("FRONTEND\\FRONTB.LZC");
  *(undefined4 *)(iVar1 + 0x24) = uVar2;
  FUN_00461980(*(undefined4 *)(iVar1 + 0x1c));
  uVar2 = FUN_00461970("FRONTEND\\FRONTB.BUN");
  *(undefined4 *)(iVar1 + 0x1c) = uVar2;
  ExceptionList = local_c;
  return;
}

