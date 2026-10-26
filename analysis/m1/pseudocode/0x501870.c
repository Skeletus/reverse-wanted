/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_ec103be6a5ce0ad6fb568d7b9b2869f1400b7c64efd2e8c00602187889ec5f3f
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00501870 at 0x501870
 * Full response: ..\rea\016-directory-caller.json
 */

void FUN_00501870(int param_1)

{
  int iVar1;
  
  iVar1 = *(int *)(param_1 + 4);
  if (*(int *)(param_1 + 8) == 0) {
    FUN_0064a980(iVar1);
  }
  FUN_0064a990(iVar1 + 8,*(int *)(iVar1 + 4) + 8 + iVar1);
  iVar1 = FUN_00501760(iVar1);
  *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(iVar1 + 0x78);
  *(undefined4 *)(param_1 + 0x14) = *(undefined4 *)(iVar1 + 0xc);
  *(int *)(param_1 + 0x18) = iVar1;
  if (*(int *)(iVar1 + 0x6c) != 0) {
    *(undefined4 *)(param_1 + 0x20) = *(undefined4 *)(iVar1 + 0x68);
    *(undefined4 *)(param_1 + 0x24) = *(undefined4 *)(iVar1 + 0x6c);
  }
  return;
}

