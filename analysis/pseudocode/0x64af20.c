/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_cbb15cd8c940ea9c36ece926e2be44a5f7af09a150f1edfe9e6df964d2fd703d
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_0064af20 at 0x64af20
 * Full response: ../rea/028-vpak-lookup-function.json
 */

int FUN_0064af20(undefined4 param_1)

{
  int iVar1;
  int in_ECX;
  int iVar2;
  int *piVar3;
  
  iVar2 = 0;
  if (0 < *(int *)(in_ECX + 4)) {
    piVar3 = (int *)(in_ECX + 0x10);
    do {
      iVar1 = FUN_00460d20(param_1,*piVar3 + *(int *)(in_ECX + 8) + in_ECX);
      if (iVar1 == 0) {
        return iVar2;
      }
      iVar2 = iVar2 + 1;
      piVar3 = piVar3 + 5;
    } while (iVar2 < *(int *)(in_ECX + 4));
  }
  return -1;
}

