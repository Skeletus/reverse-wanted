/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_bc6745c60275d1e4bb7c459448f1591c6ae8cbadc227f6c658bd9bf902217eea
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00456050 at 0x456050
 * Full response: ..\rea\027-attriblookup.json
 */

undefined4 FUN_00456050(int param_1,undefined4 param_2)

{
  int iVar1;
  int iVar2;
  uint uVar3;
  undefined4 uVar4;
  
  iVar1 = *(int *)(DAT_0090dcbc + 4);
  if (param_1 != 0) {
    uVar3 = FUN_00454db0(param_1);
    if (uVar3 < *(uint *)(iVar1 + 0xc)) {
      iVar1 = *(int *)(iVar1 + 8) + uVar3 * 0xc;
      iVar2 = *(int *)(iVar1 + 4);
      if (((iVar2 != iVar1) && (iVar2 != iVar1)) && (iVar2 != 0)) {
        uVar4 = FUN_004559b0(param_2);
        return uVar4;
      }
    }
  }
  return 0;
}

