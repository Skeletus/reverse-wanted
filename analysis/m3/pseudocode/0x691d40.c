/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_41b97326bfea4c00f7dfa0f2ee8a99630d500a8bef71312a1301fc584342e60e
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00691d40 at 0x691d40
 * Full response: ..\rea\021-engine-torque.json
 */

float10 FUN_00691d40(undefined4 param_1)

{
  float fVar1;
  int iVar2;
  int in_ECX;
  float10 fVar3;
  
  fVar3 = (float10)FUN_00672fe0(in_ECX + 0x144,param_1);
  fVar1 = (float)(((float10)*(float *)(in_ECX + 0x98) + (float10)1.0) * fVar3 * (float10)1.3558);
  iVar2 = (**(code **)(**(int **)(in_ECX + 0x48) + 0x58))();
  if (iVar2 != 6) {
    return (float10)fVar1 * (float10)*(float *)(in_ECX + 0xfc);
  }
  return (float10)fVar1;
}

