/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_f85bb2bafbbe5192825713d4f1cce4b01e32363c2ecfbf798b48e54ac2c98256
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00691ac0 at 0x691ac0
 * Full response: ..\rea\022-gear-ratio.json
 */

float10 FUN_00691ac0(uint param_1)

{
  int iVar1;
  uint uVar2;
  float *pfVar3;
  int in_ECX;
  
  iVar1 = *(int *)(in_ECX + 0x160);
  uVar2 = FUN_00452940();
  if (param_1 < uVar2) {
    return (float10)*(float *)(iVar1 + 8 + param_1 * 4);
  }
  pfVar3 = (float *)FUN_006269b0(4);
  return (float10)*pfVar3;
}

