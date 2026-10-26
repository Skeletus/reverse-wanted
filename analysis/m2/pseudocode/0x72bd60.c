/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_3b8dfe3b09361e621e39bb75cda083841c2d84c61c8b5d0adb5c928794e7def6
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_0072bd60 at 0x72bd60
 * Full response: ..\rea\020-section-handler.json
 */

undefined4 FUN_0072bd60(int *param_1)

{
  int iVar1;
  int iVar2;
  int *in_ECX;
  int iVar3;
  int *piVar4;
  int *piVar5;
  int *piVar6;
  int *piVar7;
  int local_4;
  
  iVar1 = *param_1;
  if (iVar1 != 0x34110) {
    if (iVar1 != 0x34113) {
      if (iVar1 == 0x34111) {
        in_ECX[4] = (int)(param_1 + 2);
        return 1;
      }
      if (iVar1 != 0x34112) {
        return 0;
      }
      in_ECX[6] = (int)(param_1 + 2);
      in_ECX[5] = (uint)param_1[1] >> 4;
      return 1;
    }
    piVar5 = param_1 + 2;
    in_ECX[2] = (int)piVar5;
    param_1 = (int *)(param_1[1] + 8 + (int)param_1);
    in_ECX[3] = (int)param_1;
    if (piVar5 < param_1) {
      do {
        iVar1 = 0;
        if ('\0' < *(char *)((int)piVar5 + 0x13)) {
          piVar4 = piVar5 + 5;
          do {
            iVar3 = 0;
            if (0 < in_ECX[1]) {
              iVar2 = *in_ECX;
              do {
                if (*(short *)(iVar2 + 8) == (short)*piVar4) goto LAB_0072be81;
                iVar3 = iVar3 + 1;
                iVar2 = iVar2 + 0x5c;
              } while (iVar3 < in_ECX[1]);
            }
            iVar2 = 0;
LAB_0072be81:
            piVar4[1] = iVar2;
            iVar1 = iVar1 + 1;
            piVar4 = piVar4 + 2;
          } while (iVar1 < *(char *)((int)piVar5 + 0x13));
        }
        piVar5 = piVar5 + *(char *)((int)piVar5 + 0x13) * 2 + 5;
      } while (piVar5 < (int *)in_ECX[3]);
    }
    return 1;
  }
  *in_ECX = (int)(param_1 + 2);
  in_ECX[1] = (uint)param_1[1] / 0x5c;
  local_4 = 0;
  if (0 < in_ECX[0x1b1]) {
    piVar5 = in_ECX + 0x1b2;
    do {
      iVar1 = 0;
      if (0 < in_ECX[1]) {
        piVar4 = (int *)*in_ECX;
        do {
          if ((short)piVar4[2] == (short)piVar5[2]) goto LAB_0072bdd3;
          iVar1 = iVar1 + 1;
          piVar4 = piVar4 + 0x17;
        } while (iVar1 < in_ECX[1]);
      }
      piVar4 = (int *)0x0;
LAB_0072bdd3:
      piVar6 = piVar5;
      piVar7 = piVar4;
      for (iVar1 = 0x17; iVar1 != 0; iVar1 = iVar1 + -1) {
        *piVar7 = *piVar6;
        piVar6 = piVar6 + 1;
        piVar7 = piVar7 + 1;
      }
      in_ECX[7] = in_ECX[7] + 1;
      FUN_00727de0(piVar4);
      in_ECX[in_ECX[0xb0] + 0xb1] = (int)piVar4;
      in_ECX[0xb0] = in_ECX[0xb0] + 1;
      local_4 = local_4 + 1;
      piVar5 = piVar5 + 0x17;
    } while (local_4 < in_ECX[0x1b1]);
  }
  in_ECX[0x1b1] = 0;
  return 1;
}

