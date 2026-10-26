/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_cb16a462330afc74d57af27691f2182192e892d74edce5fa7b650e4ef0dc8490
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00658dd0 at 0x658dd0
 * Full response: ../rea/033-resource-postprocess-function.json
 */

undefined4 FUN_00658dd0(int *param_1,int *param_2,undefined4 param_3,undefined4 param_4)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  
  iVar1 = *param_1;
  iVar2 = *param_2;
  if ((iVar1 != 0) && (iVar2 != 0)) {
    iVar3 = FUN_0064a9c0(0,iVar1,iVar2,0,0,0);
    iVar4 = FUN_0064a9c0(1,iVar1,iVar2,0,0,0);
    if (iVar4 == 0) {
      FUN_006589a0(iVar1,iVar2,param_4);
      return 0;
    }
    iVar4 = FUN_00465a70(iVar3,param_3);
    FUN_0064a9c0(0,iVar1,iVar2,iVar4,0,0);
    FUN_0064ab00(iVar1,iVar2);
    FUN_006589a0(iVar1,iVar2,param_4);
    FUN_006589a0(iVar4,iVar3,param_4);
    FUN_00658a00(iVar1,iVar2,param_4);
    FUN_004655f0(iVar1);
    *param_2 = iVar3;
    *param_1 = iVar4;
    return 1;
  }
  return 0;
}

