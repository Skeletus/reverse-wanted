/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_a58c402db04694ae7c46ae63f9af686bab053bbe8f136c7d3b6487f8dbefdef1
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_005dd2e0 at 0x5dd2e0
 * Full response: ../rea/030-texture-decode-function.json
 */

/* WARNING: Function: __chkstk replaced with injection: alloca_probe */

void FUN_005dd2e0(undefined4 param_1)

{
  int iVar1;
  int *piVar2;
  int iVar3;
  int iVar4;
  int in_ECX;
  undefined1 *puVar5;
  undefined1 *puVar6;
  undefined1 local_1000 [4092];
  undefined4 uStack_4;
  
  uStack_4 = 0x5dd2ea;
  if ((*(char *)(in_ECX + 0x28) == '\0') &&
     (piVar2 = (int *)FUN_00454810(0x9a4a020a,0), piVar2 != (int *)0x0)) {
    iVar1 = piVar2[1];
    iVar4 = *piVar2;
    if (iVar4 != 0) {
      FUN_00650300(iVar1);
      iVar3 = FUN_00650310(iVar1);
      if (iVar3 == 0) {
        iVar4 = FUN_0061c680(param_1,iVar1,iVar4,"Handler");
      }
      else {
        puVar5 = (undefined1 *)0x0;
        puVar6 = local_1000;
        if (0x1000 < *(uint *)(iVar1 + 8)) {
          puVar5 = _malloc(*(uint *)(iVar1 + 8));
          puVar6 = puVar5;
        }
        FUN_00650350(iVar1,puVar6);
        iVar4 = FUN_0061c680(param_1,puVar6,*(undefined4 *)(iVar1 + 8),"Handler");
        if (puVar5 != (undefined1 *)0x0) {
          thunk_FUN_007c7250(puVar5);
        }
      }
      FUN_00650300(iVar1);
      if (iVar4 == 0) {
        *(undefined1 *)(in_ECX + 0x28) = 1;
      }
    }
  }
  return;
}

