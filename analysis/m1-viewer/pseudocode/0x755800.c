/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_d6218c318994f55ed8ff0633d0bc48a66b324b946539ddb76ac7fe15ebc67514
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00755800 at 0x755800
 * Full response: ..\rea\029-wheelsetup.json
 */

void FUN_00755800(void)

{
  ushort uVar1;
  float fVar2;
  byte bVar3;
  int iVar4;
  undefined4 uVar5;
  int iVar6;
  uint *puVar7;
  int in_ECX;
  short *psVar8;
  uint uVar9;
  int iVar10;
  int local_4c;
  int local_48;
  int local_44;
  int local_40;
  int local_3c;
  int local_38;
  uint local_34;
  float local_30;
  float local_2c;
  float local_20;
  float local_1c;
  float local_18;
  
  FUN_0045fb70(in_ECX + 0x90,in_ECX + 0xa0);
  local_48 = 0;
  do {
    local_44 = *(int *)(in_ECX + 0x1628);
    if (local_44 <= *(int *)(in_ECX + 0x162c)) {
      puVar7 = (uint *)(in_ECX + 0xb84 + (local_44 + local_48 * 5) * 4);
      do {
        uVar9 = *puVar7 & 0xfffffffc;
        if ((uVar9 != 0) && (*(int *)(uVar9 + 8) != 0)) {
          FUN_00501480();
          FUN_0045f2e0(uVar9);
          *puVar7 = *puVar7 & 1;
        }
        local_44 = local_44 + 1;
        puVar7 = puVar7 + 1;
      } while (local_44 <= *(int *)(in_ECX + 0x162c));
    }
    local_48 = local_48 + 1;
  } while (local_48 < 0x4c);
  iVar10 = *(int *)(in_ECX + 0x84);
  local_4c = 0;
  do {
    local_38 = *(int *)(iVar10 + 0x48 + local_4c * 4);
    if (local_38 != 0) {
      local_48 = *(int *)(in_ECX + 0x1628);
      if (local_48 <= *(int *)(in_ECX + 0x162c)) {
        do {
          iVar4 = FUN_00739b40(local_4c,&local_40,&local_3c,DAT_00925e90 == 3);
          iVar6 = local_48;
          if (iVar4 != 0) {
            iVar6 = local_40;
            if (local_40 < local_48) {
              iVar6 = local_48;
            }
            if (local_3c < iVar6) {
              iVar6 = local_3c;
            }
          }
          local_34 = FUN_00751540(0,iVar6);
          if (local_34 != 0) {
            uVar9 = FUN_00465f70();
            iVar6 = local_48 + local_4c * 5;
            puVar7 = (uint *)(in_ECX + 0xb84 + iVar6 * 4);
            *puVar7 = *(uint *)(in_ECX + 0xb84 + iVar6 * 4) & 1 | uVar9;
            FUN_00506af0(local_34);
            if (*(int *)(uVar9 + 0xc) == 0) {
              FUN_00501480();
              FUN_0045f2e0(uVar9);
              *puVar7 = *puVar7 & 1;
            }
            else {
              if ((local_4c < 0x46) || (0x4b < local_4c)) {
                if (local_4c == 0x3f) {
                  uVar1 = *(ushort *)(*(int *)(iVar10 + 0x144) + 10);
                  if (uVar1 != 0xffff) {
                    local_34 = (uint)*(short *)(*(int *)(DAT_009b09d4 + 0x14) + (uint)uVar1 * 2);
                    psVar8 = (short *)(*(int *)(DAT_009b09d4 + 0x14) + (uint)uVar1 * 2);
                    iVar6 = 0;
                    if (0 < (int)local_34) {
                      do {
                        psVar8 = psVar8 + 1;
                        iVar4 = *(int *)(DAT_009b09d4 + 0x1c) + *psVar8 * 8;
                        if (*(int *)(*(int *)(DAT_009b09d4 + 0x1c) + *psVar8 * 8) == 0x721aff7c) {
                          if ((iVar4 != 0) && (*(int *)(iVar4 + 4) != 0)) {
                            FUN_004fb6e0(in_ECX + 0x5a8,0x49,0);
                            *(undefined4 *)(in_ECX + 0xf8) = 1;
                            goto LAB_00755a74;
                          }
                          break;
                        }
                        iVar6 = iVar6 + 1;
                      } while (iVar6 < (int)local_34);
                    }
                  }
                  FUN_004fb6e0(in_ECX + 0x23c,0x49,0);
                  *(undefined4 *)(in_ECX + 0xf8) = 0;
                  goto LAB_00755a74;
                }
                uVar5 = 0x49;
                iVar6 = in_ECX + 0x23c;
              }
              else {
                uVar5 = 8;
                iVar6 = local_4c * 0x60 + -0x112c + in_ECX;
              }
              FUN_004fb6e0(iVar6,uVar5,0);
            }
          }
LAB_00755a74:
          local_48 = local_48 + 1;
        } while (local_48 <= *(int *)(in_ECX + 0x162c));
      }
      switch(local_4c) {
      case 0:
      case 2:
      case 3:
      case 10:
      case 0xb:
      case 0xc:
      case 0xf:
      case 0x10:
      case 0x17:
      case 0x21:
      case 0x2a:
      case 0x2c:
      case 0x3e:
      case 0x3f:
        if ((*(uint *)(in_ECX + 0xb84 + (local_4c * 5 + *(int *)(in_ECX + 0x1628)) * 4) & 0xfffffffc
            ) != 0) {
          FUN_00501570(&local_30,&local_20);
          FUN_0045fd30(in_ECX + 0x90,in_ECX + 0xa0,&local_30,&local_20);
        }
      }
    }
    local_4c = local_4c + 1;
  } while (local_4c < 0x4c);
  local_48 = *(int *)(in_ECX + 0x1628);
  if (local_48 <= *(int *)(in_ECX + 0x162c)) {
    puVar7 = (uint *)(in_ECX + 0x10c0 + local_48 * 4);
    do {
      local_34 = puVar7[-5] & 0xfffffffc;
      if ((local_34 != 0) && ((*puVar7 & 0xfffffffc) == 0)) {
        uVar9 = FUN_00465f70();
        *puVar7 = *puVar7 & 1 | uVar9;
        FUN_00506af0(*(undefined4 *)(local_34 + 8));
        if (*(int *)(uVar9 + 0xc) == 0) {
          FUN_00501480();
          FUN_0045f2e0(uVar9);
          *puVar7 = *puVar7 & 1;
        }
        else {
          FUN_004fb6e0(in_ECX + 0x23c,0x49,0);
        }
      }
      local_34 = puVar7[-0xd7] & 0xfffffffc;
      if ((local_34 != 0) && ((puVar7[-0xa5] & 0xfffffffc) == 0)) {
        uVar9 = FUN_00465f70();
        puVar7[-0xa5] = puVar7[-0xa5] & 1 | uVar9;
        FUN_00506af0(*(undefined4 *)(local_34 + 8));
        if (*(int *)(uVar9 + 0xc) == 0) {
          FUN_00501480();
          FUN_0045f2e0(uVar9);
          puVar7[-0xa5] = puVar7[-0xa5] & 1;
        }
        else {
          FUN_004fb6e0(in_ECX + 0x23c,0x49,0);
        }
      }
      local_48 = local_48 + 1;
      puVar7 = puVar7 + 1;
    } while (local_48 <= *(int *)(in_ECX + 0x162c));
  }
  uVar9 = *(uint *)(in_ECX + 0x10c0 + *(int *)(in_ECX + 0x1628) * 4);
  if ((*(uint *)(in_ECX + 0x10ac + *(int *)(in_ECX + 0x1628) * 4) & 0xfffffffc) != 0) {
    FUN_00501570(&local_20,&local_30);
    fVar2 = local_2c - local_1c;
    if (fVar2 < 0.0) {
      fVar2 = -fVar2;
    }
    *(float *)(in_ECX + 0x120) = fVar2;
    fVar2 = local_30 - local_20;
    if (fVar2 < 0.0) {
      fVar2 = -fVar2;
    }
    *(float *)(in_ECX + 0x128) = fVar2 * 0.5;
  }
  if ((uVar9 & 0xfffffffc) != 0) {
    FUN_00501570(&local_20,&local_30);
    local_2c = local_2c - local_1c;
    if (local_2c < 0.0) {
      local_2c = -local_2c;
    }
    *(float *)(in_ECX + 300) = local_2c;
    *(float *)(in_ECX + 0x124) = local_2c;
    local_30 = local_30 - local_20;
    if (local_30 < 0.0) {
      local_30 = -local_30;
    }
    *(float *)(in_ECX + 300) = local_30 * 0.5;
  }
  local_1c = *(float *)(in_ECX + 0x94) + *(float *)(in_ECX + 0xa4);
  local_18 = (*(float *)(in_ECX + 0x98) + *(float *)(in_ECX + 0xa8)) * 0.5;
  *(float *)(in_ECX + 0xb8) = local_18;
  *(float *)(in_ECX + 0xb0) = (*(float *)(in_ECX + 0x90) + *(float *)(in_ECX + 0xa0)) * 0.5;
  *(float *)(in_ECX + 0xb4) = local_1c * 0.5;
  if (*(int *)(iVar10 + 0x48) != 0) {
    uVar5 = FUN_00751540(0,*(undefined4 *)(in_ECX + 0x1628));
    iVar6 = FUN_00505340(uVar5);
    if (iVar6 != 0) {
      uVar5 = FUN_004fbac0(0xc93b73fd);
      *(undefined4 *)(in_ECX + 0x1284) = uVar5;
      uVar5 = FUN_004fbac0(0xf0a9f3cf);
      *(undefined4 *)(in_ECX + 0x1288) = uVar5;
      uVar5 = FUN_004fbac0(0x90c81258);
      goto LAB_00755db0;
    }
  }
  uVar5 = 0;
  *(undefined4 *)(in_ECX + 0x1284) = 0;
  *(undefined4 *)(in_ECX + 0x1288) = 0;
LAB_00755db0:
  *(undefined4 *)(in_ECX + 0x128c) = uVar5;
  bVar3 = 1;
  if ((*(int *)(iVar10 + 0xf8) != 0) && ((*(byte *)(*(int *)(iVar10 + 0xf8) + 5) & 0xe0) != 0)) {
    bVar3 = 0;
  }
  iVar10 = *(int *)(in_ECX + 0x1628);
  if (iVar10 <= *(int *)(in_ECX + 0x162c)) {
    puVar7 = (uint *)(in_ECX + 0xf08 + iVar10 * 4);
    do {
      *puVar7 = *puVar7 & 0xfffffffc | (uint)bVar3;
      iVar10 = iVar10 + 1;
      puVar7 = puVar7 + 1;
    } while (iVar10 <= *(int *)(in_ECX + 0x162c));
  }
  FUN_00737c00(0,0x2e,0x33);
  return;
}

