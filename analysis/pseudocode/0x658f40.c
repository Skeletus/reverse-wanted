/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_33191eb5fbd2ee9c646ed01c781eb941194b2fc0c7520ceb8ec080cadecd3fcf
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00658f40 at 0x658f40
 * Full response: ../rea/032-compressed-resource-function.json
 */

void FUN_00658f40(void)

{
  int iVar1;
  int iVar2;
  int in_ECX;
  
  if ((*(int *)(in_ECX + 0x30) == 0) && (*(int *)(in_ECX + 0x2c) == 0)) {
    if (((*(byte *)(in_ECX + 0x10) & 8) != 0) && (iVar1 = *(int *)(in_ECX + 0x3c), iVar1 != 0)) {
      iVar2 = FUN_00650310(iVar1);
      if (iVar2 != 0) {
        iVar2 = *(int *)(iVar1 + 8);
        *(int *)(in_ECX + 0x40) = iVar2;
        *(undefined4 *)(in_ECX + 0x3c) = 0;
        if (iVar2 != 0) {
          FUN_0064ac00(0);
          FUN_00650350(iVar1,*(undefined4 *)(in_ECX + 0x3c));
        }
        FUN_004655f0(iVar1);
      }
    }
    FUN_00658dd0((int *)(in_ECX + 0x3c),(undefined4 *)(in_ECX + 0x40),*(undefined4 *)(in_ECX + 0x28)
                 ,*(undefined4 *)(in_ECX + 0x24));
    if ((*(byte *)(in_ECX + 0x10) & 4) != 0) {
      if (*(int *)(in_ECX + 0x3c) != 0) {
        FUN_0064ac80();
      }
      *(undefined4 *)(in_ECX + 0x40) = 0;
    }
    *(undefined4 *)(in_ECX + 0x30) = 1;
  }
  return;
}

