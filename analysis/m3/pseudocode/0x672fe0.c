/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_1daa0bb911efb75510eca4cffac116fbae600a99411520b7ad31da19f7b7d3a5
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00672fe0 at 0x672fe0
 * Full response: ..\rea\023-torque-interpolation.json
 */

uint FUN_00672fe0(int param_1)

{
  int iVar1;
  uint uVar2;
  uint uVar3;
  uint uVar4;
  
  uVar2 = FUN_00452940();
  if (uVar2 < 2) {
    return uVar2;
  }
  uVar3 = FUN_007c4b80();
  uVar4 = FUN_00452940();
  if (uVar4 <= uVar3) {
    FUN_006269b0(4);
  }
  uVar4 = uVar2 - 1;
  if (uVar3 + 1 < uVar2 - 1) {
    uVar4 = uVar3 + 1;
  }
  iVar1 = *(int *)(param_1 + 8);
  uVar2 = FUN_00452940();
  if (uVar4 < uVar2) {
    return iVar1 + 8 + uVar4 * 4;
  }
  uVar2 = FUN_006269b0(4);
  return uVar2;
}

