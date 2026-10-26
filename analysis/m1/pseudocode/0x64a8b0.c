/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_64c190737c15a3680cad3b392295f2875288e03d522b0b5f0ab3fc1e8a0b73e0
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_0064a8b0 at 0x64a8b0
 * Full response: ..\rea\002-chunk-handler.json
 */

undefined4 FUN_0064a8b0(int *param_1)

{
  int iVar1;
  undefined4 uVar2;
  undefined **ppuVar3;
  
  if (*param_1 == 0) {
    return 1;
  }
  iVar1 = FUN_0045d650(*param_1);
  if (iVar1 != 0) {
    uVar2 = (**(code **)(iVar1 + 8))(param_1);
    return uVar2;
  }
  ppuVar3 = &PTR_FUN_008f7dd8;
  do {
    iVar1 = (*(code *)*ppuVar3)(param_1);
    if (iVar1 != 0) {
      return 1;
    }
    ppuVar3 = ppuVar3 + 1;
  } while ((int)ppuVar3 < 0x8f7e40);
  return 0;
}

