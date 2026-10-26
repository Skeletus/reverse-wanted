/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_8db08ef88edef9b5ce00af9a304fc520eee445979ba4ee9cd8959468ae65ead9
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00737000 at 0x737000
 * Full response: ..\rea\024-partposition.json
 */

void FUN_00737000(int param_1,undefined4 *param_2)

{
  undefined4 uVar1;
  undefined4 uVar2;
  undefined4 *puVar3;
  int in_ECX;
  int iVar4;
  float *pfVar5;
  
  puVar3 = (undefined4 *)(param_1 * 0x20 + in_ECX);
  iVar4 = 0;
  if (0 < (int)(&DAT_0090504c)[param_1 * 0x14]) {
    pfVar5 = (float *)(&DAT_00905050 + param_1 * 0x14);
    do {
      if (0.01 < ABS(1.0 - SQRT(pfVar5[2] * pfVar5[2] + pfVar5[1] * pfVar5[1] + *pfVar5 * *pfVar5)))
      {
        FUN_0045f490(pfVar5,pfVar5);
      }
      iVar4 = iVar4 + 1;
      pfVar5 = pfVar5 + 4;
    } while (iVar4 < (int)(&DAT_0090504c)[param_1 * 0x14]);
  }
  uVar1 = param_2[1];
  uVar2 = param_2[2];
  *puVar3 = *param_2;
  puVar3[1] = uVar1;
  puVar3[2] = uVar2;
  return;
}

