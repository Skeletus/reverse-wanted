/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_1c2b0d4b7d00130c0402f1b3e8be1b53be19b26b607ddebf6436b15322f5dfc3
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00737ad0 at 0x737ad0
 * Full response: ..\rea\052-wheelposition-get.json
 */

undefined4 FUN_00737ad0(uint param_1,undefined4 *param_2)

{
  float fVar1;
  float *pfVar2;
  int in_ECX;
  undefined4 *puVar3;
  
  if ((*(int *)(in_ECX + 0x318) != 0) && (param_2 != (undefined4 *)0x0)) {
    puVar3 = (undefined4 *)((param_1 + 1) * 0x10 + *(int *)(*(int *)(in_ECX + 0x318) + 0x17b4));
    *param_2 = *puVar3;
    param_2[1] = puVar3[1];
    param_2[2] = puVar3[2];
    param_2[3] = puVar3[3];
    pfVar2 = (float *)FUN_00454810(0x8d5beb72,param_1 >> 1);
    if (pfVar2 == (float *)0x0) {
      pfVar2 = (float *)FUN_006269b0(4);
    }
    fVar1 = *pfVar2;
    param_2[3] = 0x3f800000;
    param_2[2] = fVar1 + (float)param_2[2];
    return 1;
  }
  return 0;
}

