/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_52249c6cfc851c69d261fe3792f09ace3673207f0fc21d48aecf35a4d9e9b194
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_006d7660 at 0x6d7660
 * Full response: ..\rea\015-draw.json
 */

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_006d7660(void)

{
  int iVar1;
  int *piVar2;
  int *piVar3;
  int *in_ECX;
  int iVar4;
  int iVar5;
  
  FUN_006c6d10(in_ECX + 9,in_ECX[3]);
  FUN_006c8000(in_ECX[7],DAT_00982a20[1]);
  iVar4 = 0;
  if (in_ECX[1] == 0) {
    iVar4 = *(int *)in_ECX[2];
    switch(*(undefined4 *)(DAT_00982c80 + 4)) {
    case 0:
    case 1:
    case 3:
    case 4:
    case 5:
    case 0x12:
      if (0 < DAT_00901830) {
        (**(code **)(**(int **)(DAT_00982c80 + 0x48) + 0x78))
                  (*(int **)(DAT_00982c80 + 0x48),
                   *(undefined4 *)(*(int *)(DAT_00982c80 + 0x44) + 0x86c),
                   _DAT_00982ba8 + (1.0 - _DAT_008fae68));
      }
    }
  }
  if (in_ECX[5] != 0) {
    FUN_006c7420(in_ECX[5],in_ECX[7]);
  }
  if (in_ECX[6] != 0) {
    FUN_006c76e0(in_ECX[6],in_ECX[3]);
  }
  if (in_ECX[1] != 0) {
    piVar2 = (int *)*in_ECX;
    (**(code **)(*DAT_00982bdc + 0xe4))(DAT_00982bdc,0xe,0);
    DAT_00982ca0 = 0;
    iVar4 = *(int *)(in_ECX[4] + 0x14);
    piVar3 = *(int **)(in_ECX[4] + 0x48);
    (**(code **)(*piVar3 + 0x104))(piVar3);
    if (0 < iVar4) {
      do {
        (**(code **)(*DAT_00982bdc + 0x14c))(DAT_00982bdc,5,*piVar2 + -2,piVar2 + 1,0x18);
        iVar4 = iVar4 + -1;
      } while (iVar4 != 0);
    }
    (**(code **)(*DAT_00982bdc + 0xe4))(DAT_00982bdc,0xe,1);
    _DAT_00987b04 = _DAT_00987b04 + 1;
    FUN_0045f2e0(piVar2);
    return;
  }
  iVar1 = *in_ECX;
  if (in_ECX[8] != 0) {
    FUN_006c7f50(in_ECX[8],iVar1);
  }
  if ((*(int *)(iVar1 + 0x54) == 0) && (*(int *)(iVar1 + 0x3c) != 0)) {
    if (2 < DAT_00982ce4) {
      return;
    }
    if (*(int *)(iVar4 + 0x28) == 0) {
      return;
    }
    FUN_006be590();
    DAT_00982ce4 = DAT_00982ce4 + 1;
  }
  if (*(int *)(iVar1 + 0x54) != DAT_00982ca0) {
    (**(code **)(*DAT_00982bdc + 400))
              (DAT_00982bdc,0,*(int *)(iVar1 + 0x54),0,*(undefined4 *)(DAT_00982c80 + 8));
    DAT_00982ca0 = *(int *)(iVar1 + 0x54);
    _DAT_00987b08 = _DAT_00987b08 + 1;
  }
  if (*(int *)(iVar4 + 0x28) != DAT_00982ca4) {
    (**(code **)(*DAT_00982bdc + 0x1a0))(DAT_00982bdc,*(int *)(iVar4 + 0x28));
    DAT_00982ca4 = *(int *)(iVar4 + 0x28);
    _DAT_00987b0c = _DAT_00987b0c + 1;
  }
  if ((*(int *)(iVar4 + 0x2c) != 0) && (*(uint *)(iVar1 + 0x3c) < 0xffff)) {
    iVar4 = *(int *)(in_ECX[4] + 0x14);
    iVar5 = *(int *)(DAT_00982c80 + 4);
    if (((iVar5 == 0x13) && (DAT_00982bad != '\0')) ||
       ((((DAT_00982b25 == '\0' || (*DAT_00982a20 != 0)) && (*(char *)(DAT_00982c80 + 0x40) != '\0')
         ) && (((iVar5 == 0 || (iVar5 == 4)) || (iVar5 == 2)))))) {
      iVar4 = 1;
    }
    if (0 < iVar4) {
      iVar5 = 0;
      do {
        if (0 < iVar5) {
          (**(code **)(**(int **)(in_ECX[4] + 0x48) + 0x108))(*(int **)(in_ECX[4] + 0x48));
          (**(code **)(**(int **)(in_ECX[4] + 0x48) + 0x100))(*(int **)(in_ECX[4] + 0x48),iVar5);
        }
        (**(code **)(**(int **)(in_ECX[4] + 0x48) + 0x104))(*(int **)(in_ECX[4] + 0x48));
        (**(code **)(*DAT_00982bdc + 0x148))
                  (DAT_00982bdc,4,0,0,*(undefined4 *)(iVar1 + 0x58),*(undefined4 *)(iVar1 + 0x44),
                   *(undefined4 *)(iVar1 + 0x40));
        DAT_00987b00 = DAT_00987b00 + 1;
        iVar5 = iVar5 + 1;
      } while (iVar5 < iVar4);
    }
    DAT_00987b10 = DAT_00987b10 + *(uint *)(iVar1 + 0x3c) / 3;
  }
  return;
}

