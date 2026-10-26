/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_c1e3ae0aa7bed4b84a61bbedc03e11d0de91cfab3945cec692f2889704c4ce4d
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_006e44c0 at 0x6e44c0
 * Full response: ..\rea\016-material.json
 */

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_006e44c0(undefined4 *param_1,undefined4 param_2,int param_3)

{
  float fVar1;
  float *pfVar2;
  int *piVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  undefined4 uVar8;
  undefined4 *puVar9;
  int iVar10;
  int iVar11;
  float *pfVar12;
  uint uVar13;
  undefined *puVar14;
  float *pfVar15;
  undefined4 *puVar16;
  float *pfVar17;
  float *pfVar18;
  int *piVar19;
  float10 fVar20;
  float10 fVar21;
  undefined4 uVar22;
  float *pfVar23;
  float fVar24;
  float fVar25;
  float fVar26;
  float fVar27;
  float fStack_424;
  float fStack_420;
  float local_41c;
  float local_418;
  float local_414;
  float *local_410;
  float *local_40c;
  float local_408;
  float fStack_404;
  float fStack_400;
  undefined4 local_3fc;
  float fStack_3f8;
  float fStack_3f4;
  float local_3f0;
  float local_3ec;
  float local_3e8;
  undefined4 local_3e4;
  float local_3e0;
  undefined4 uStack_3d8;
  undefined4 uStack_3d4;
  float local_3d0;
  float local_3cc;
  float local_3c8;
  undefined4 uStack_3c4;
  undefined4 uStack_3c0;
  undefined4 uStack_3bc;
  undefined4 *local_3b8;
  undefined4 uStack_3b4;
  undefined4 uStack_3b0;
  float fStack_3ac;
  float fStack_3a8;
  float afStack_3a4 [30];
  undefined1 auStack_32c [28];
  undefined1 local_310 [8];
  undefined4 auStack_308 [3];
  undefined1 auStack_2fc [100];
  undefined1 auStack_298 [8];
  float local_290;
  float local_28c;
  float local_288;
  undefined1 auStack_264 [44];
  undefined4 auStack_238 [3];
  undefined1 auStack_22c [32];
  undefined1 auStack_20c [16];
  undefined1 auStack_1fc [188];
  undefined1 local_140 [84];
  void *pvStack_ec;
  undefined4 uStack_d8;
  void *pvStack_1c;
  undefined1 *puStack_18;
  undefined4 local_14;
  
  local_14 = 0xffffffff;
  puStack_18 = &LAB_0087e6eb;
  pvStack_1c = ExceptionList;
  local_3b8 = &DAT_00919c70 + param_3 * 0x1c;
  _DAT_00982cfc = param_3;
  DAT_00982d01 = 1;
  ExceptionList = &pvStack_1c;
  if (DAT_00982c08 != 0) {
    ExceptionList = &pvStack_1c;
    FUN_006bd3b0((&DAT_00919cd0)[param_3 * 0x1c],1);
  }
  iVar11 = param_1[0x10];
  _DAT_00982d30 = *(float *)(iVar11 + 0x40);
  _DAT_00982d34 = *(float *)(iVar11 + 0x44);
  _DAT_00982d38 = *(float *)(iVar11 + 0x48);
  local_41c = _DAT_00982d38;
  FUN_0045f490(&local_3f0,DAT_009b392c + 0x180);
  local_3cc = local_3ec * _DAT_008faeb8;
  local_28c = local_3ec;
  local_3c8 = local_3e8 * _DAT_008faeb8;
  local_288 = local_3e8;
  local_290 = local_3f0;
  _DAT_00982d50 = local_3f0 * _DAT_008faeb8 + _DAT_00982d30;
  local_410 = (float *)0x0;
  local_40c = (float *)0x0;
  _DAT_00982d54 = local_3cc + _DAT_00982d34;
  local_408 = 1.0;
  _DAT_00982d58 = local_3c8 + _DAT_00982d38;
  local_3e8 = _DAT_00982d58;
  FUN_006cf0a0(local_140,&DAT_00982d50,&DAT_00982d30,&local_410);
  FUN_004700d0(local_140,DAT_00925970);
  FUN_006d7950(param_3);
  FUN_006e2a40();
  FUN_006e2a40();
  iVar11 = param_1[0x10];
  local_41c = (float)(uint)*(ushort *)(iVar11 + 0xc4);
  local_418 = ((float)*(int *)(param_1[0x18] + 0x18) / (float)*(int *)(param_1[0x18] + 0x14)) *
              _DAT_00901ab8;
  uVar8 = FUN_007c4b80();
  fVar20 = (float10)FUN_0045db30(uVar8);
  local_41c = (float)fVar20;
  fVar21 = (float10)FUN_0045dbf0(uVar8);
  fVar20 = (float10)local_41c;
  local_41c = (float)(uint)*(ushort *)(iVar11 + 0xc4);
  local_414 = (float)((float10)1.0 / (fVar20 / fVar21));
  uVar8 = FUN_007c4b80();
  fVar20 = (float10)FUN_0045db30(uVar8);
  local_41c = (float)fVar20;
  fVar20 = (float10)FUN_0045dbf0(uVar8);
  _DAT_00983e04 = 0;
  _DAT_00983e08 = 0;
  _DAT_00983e0c = 0;
  _DAT_00983e10 = 0;
  _DAT_00983e18 = 0;
  _DAT_00983e1c = 0;
  _DAT_00983e20 = 0;
  _DAT_00983e24 = 0;
  _DAT_00983e30 = 0;
  _DAT_00983e34 = 0;
  _DAT_00983e00 = local_414;
  _DAT_00983e2c = 0x3f800000;
  _DAT_00983e3c = 0;
  _DAT_00983e28 = _DAT_00901ab0 / (_DAT_00901ab0 - DAT_00901aac);
  _DAT_00983e14 = (float)-((float10)1.0 / ((float10)local_41c / fVar20));
  _DAT_00983e38 = -(DAT_00901aac * _DAT_00983e28);
  puVar9 = (undefined4 *)FUN_006c8cd0(&DAT_00983e00);
  puVar16 = &DAT_00986df0;
  for (iVar10 = 0x36; iVar10 != 0; iVar10 = iVar10 + -1) {
    *puVar16 = *puVar9;
    puVar9 = puVar9 + 1;
    puVar16 = puVar16 + 1;
  }
  DAT_00982d04 = *param_1;
  local_41c = (float)(uint)*(ushort *)(iVar11 + 0xc4);
  local_418 = ((float)*(int *)(param_1[0x18] + 0x18) / (float)*(int *)(param_1[0x18] + 0x14)) *
              _DAT_00901aa8;
  uVar8 = FUN_007c4b80();
  fVar20 = (float10)FUN_0045db30(uVar8);
  local_41c = (float)fVar20;
  fVar21 = (float10)FUN_0045dbf0(uVar8);
  fVar20 = (float10)local_41c;
  local_41c = (float)(uint)*(ushort *)(iVar11 + 0xc4);
  local_414 = (float)((float10)1.0 / (fVar20 / fVar21));
  uVar8 = FUN_007c4b80();
  fVar20 = (float10)FUN_0045db30(uVar8);
  local_41c = (float)fVar20;
  fVar20 = (float10)FUN_0045dbf0(uVar8);
  _DAT_00983e04 = 0;
  _DAT_00983e08 = 0;
  _DAT_00983e0c = 0;
  _DAT_00983e10 = 0;
  _DAT_00983e18 = 0;
  _DAT_00983e1c = 0;
  _DAT_00983e20 = 0;
  _DAT_00983e24 = 0;
  _DAT_00983e30 = 0;
  _DAT_00983e34 = 0;
  _DAT_00983e00 = local_414;
  _DAT_00983e2c = 0x3f800000;
  _DAT_00983e3c = 0;
  _DAT_00983e28 = _DAT_00901ab0 / (_DAT_00901ab0 - DAT_00901aac);
  _DAT_00983e14 = (float)-((float10)1.0 / ((float10)local_41c / fVar20));
  _DAT_00983e38 = -(DAT_00901aac * _DAT_00983e28);
  puVar9 = (undefined4 *)FUN_006c8cd0(&DAT_00983e00);
  puVar16 = &DAT_00987ce0;
  for (iVar11 = 0x36; iVar11 != 0; iVar11 = iVar11 + -1) {
    *puVar16 = *puVar9;
    puVar9 = puVar9 + 1;
    puVar16 = puVar16 + 1;
  }
  FUN_006c6810(0,5,2);
  FUN_00444fe0(local_310,*param_1);
  _DAT_00982d08 = 0;
  local_41c = DAT_00901aac;
  pfVar17 = (float *)(DAT_00987b58 + 0x14);
  fVar1 = _DAT_00901ab0;
  for (uVar13 = 0; (DAT_00987b58 != 0 && (uVar13 < (uint)((DAT_00987b5c - DAT_00987b58) / 0x18)));
      uVar13 = uVar13 + 1) {
    if (pfVar17[-3] <= local_41c) {
      local_41c = pfVar17[-3];
    }
    if (fVar1 <= *pfVar17) {
      fVar1 = *pfVar17;
    }
    pfVar17 = pfVar17 + 6;
  }
  local_3ec = 0.0;
  local_3e8 = 0.0;
  local_3e4 = 0;
  local_14 = 0;
  if (DAT_00988054 == (float *)0x0) {
    iVar11 = 0;
  }
  else {
    iVar11 = ((int)DAT_00988058 - (int)DAT_00988054) / 0x18;
  }
  FUN_006e3bc0(iVar11 * 8 + 8);
  puVar14 = &DAT_00986e68;
  do {
    FUN_006e4370(puVar14);
    puVar14 = puVar14 + 0xc;
  } while ((int)puVar14 < 0x986ec8);
  pfVar17 = DAT_00988054;
  if (DAT_00988054 != DAT_00988058) {
    do {
      pfVar23 = pfVar17 + 6;
      uVar13 = 0;
      do {
        if ((uVar13 & 4) == 0) {
          local_3c8 = pfVar17[5];
        }
        else {
          local_3c8 = pfVar17[2];
        }
        if ((uVar13 & 2) == 0) {
          local_3cc = pfVar17[4];
        }
        else {
          local_3cc = pfVar17[1];
        }
        if ((uVar13 & 1) == 0) {
          local_3d0 = pfVar17[3];
        }
        else {
          local_3d0 = *pfVar17;
        }
        FUN_006e4370(&local_3d0);
        uVar13 = uVar13 + 1;
      } while ((int)uVar13 < 8);
      pfVar17 = pfVar23;
    } while (pfVar23 != DAT_00988058);
  }
  local_3e0 = _DAT_00901aa0 + 0.1;
  D3DXVec3TransformNormal(&local_3fc,&local_290,*param_1);
  pfVar17 = &local_408;
  D3DXVec3Normalize(pfVar17);
  fStack_424 = (float)local_40c * -1.0 - local_408 * 0.0;
  fStack_420 = local_408 * 0.0 - (float)local_410 * -1.0;
  local_41c = (float)local_410 * 0.0 - (float)local_40c * 0.0;
  local_3f0 = fStack_424;
  local_3ec = fStack_420;
  local_3e8 = local_41c;
  D3DXVec3Normalize(&local_3f0,&local_3f0);
  fVar1 = local_3f0 * local_414 - (float)local_410 * fStack_3f4;
  local_3cc = (float)local_410 * fStack_3f8 - local_3f0 * local_418;
  fStack_424 = fStack_3f4 * local_418 - local_414 * fStack_3f8;
  local_3d0 = fVar1;
  local_3c8 = fStack_424;
  D3DXVec3Normalize(&local_3d0,&local_3d0);
  pfVar2 = local_40c;
  pfVar23 = local_410;
  _DAT_00988000 = fStack_420;
  _DAT_00988004 = local_41c;
  _DAT_00988008 = local_418;
  local_3cc = fStack_400;
  local_3c8 = fStack_420;
  uStack_3c4 = uStack_3d8;
  uStack_3bc = local_3fc;
  local_3b8 = (undefined4 *)local_41c;
  uStack_3b4 = uStack_3d4;
  uStack_3c0 = 0;
  uStack_3b0 = 0;
  fStack_3ac = fStack_3f8;
  fStack_3a8 = local_418;
  afStack_3a4[0] = local_3d0;
  afStack_3a4[1] = 0.0;
  afStack_3a4[2] = 0.0;
  afStack_3a4[3] = 0.0;
  afStack_3a4[4] = 0.0;
  afStack_3a4[5] = 1.0;
  if (local_410 == (float *)0x0) {
    iVar11 = 0;
  }
  else {
    iVar11 = ((int)local_40c - (int)local_410) / 0xc;
  }
  fVar25 = 1.68156e-44;
  fVar24 = 1.68156e-44;
  pfVar15 = local_410;
  D3DXVec3TransformCoordArray(local_410,0xc,local_410,0xc,&local_3cc,iVar11);
  FUN_006e0e30(&stack0xfffffbd4);
  fVar27 = 0.0;
  fStack_404 = (afStack_3a4[5] + afStack_3a4[2]) * 0.5;
  fVar26 = 0.0;
  local_408 = (afStack_3a4[4] + afStack_3a4[1]) * 0.5;
  local_40c = (float *)((afStack_3a4[3] + afStack_3a4[0]) * 0.5);
  fVar6 = (float)local_40c + _DAT_009885c0;
  fVar7 = 0.0;
  while (pfVar23 != pfVar2) {
    pfVar12 = pfVar23 + 3;
    fVar4 = pfVar23[2] - (afStack_3a4[2] - local_41c);
    pfVar18 = pfVar23 + 1;
    local_40c = (float *)(*pfVar23 - fVar6);
    pfVar23 = pfVar12;
    if (0.0 < fVar4) {
      fVar5 = (float)local_40c * (1.0 / fVar4);
      if (fVar26 <= ABS(fVar5)) {
        fVar26 = ABS(fVar5);
      }
      fVar5 = (1.0 / fVar4) * (*pfVar18 - (local_408 + _DAT_009885bc));
      if (fVar27 <= ABS(fVar5)) {
        fVar27 = ABS(fVar5);
      }
      if (fVar7 <= fVar4) {
        fVar7 = fVar4;
      }
    }
  }
  D3DXMatrixTranslation
            (auStack_1fc,-fVar6,-(local_408 + _DAT_009885bc),-(afStack_3a4[2] - local_41c));
  fVar27 = (float)pfVar15 * fVar1 * _DAT_00901a98;
  fVar26 = fVar24 * fVar1 * _DAT_00901a94;
  D3DXMatrixPerspectiveLH(&local_28c,fVar26 + fVar26,fVar27 + fVar27,fVar1,fVar25 * _DAT_00901a9c);
  D3DXMatrixMultiply(&fStack_3f4,&fStack_3f4,auStack_20c);
  D3DXMatrixMultiply(&fStack_400,&fStack_400,auStack_298);
  uStack_3b4 = 0x3f800000;
  uStack_3b0 = 0;
  fStack_3ac = 0.0;
  fStack_3a8 = 0.0;
  afStack_3a4[0] = 0.0;
  afStack_3a4[1] = 0.0;
  afStack_3a4[2] = -1.0;
  afStack_3a4[3] = 0.0;
  afStack_3a4[4] = 0.0;
  afStack_3a4[5] = 1.0;
  afStack_3a4[6] = 0.0;
  afStack_3a4[7] = 0.0;
  afStack_3a4[8] = 0.0;
  afStack_3a4[9] = -0.5;
  afStack_3a4[10] = 1.5;
  afStack_3a4[0xb] = 1.0;
  D3DXMatrixOrthoLH(auStack_264,DAT_00901a84,DAT_00901a88,DAT_00901a8c,DAT_00901a90);
  D3DXMatrixMultiply(&uStack_3b4,&uStack_3b4,auStack_264);
  pfVar23 = &local_418;
  D3DXMatrixMultiply(pfVar23,pfVar23,&uStack_3c0);
  D3DXMatrixMultiply(auStack_2fc,*param_1);
  fVar1 = *pfVar17;
  puVar9 = auStack_308;
  puVar16 = (undefined4 *)((int)fVar1 + 0x40);
  for (iVar11 = 0x10; iVar11 != 0; iVar11 = iVar11 + -1) {
    *puVar16 = *puVar9;
    puVar9 = puVar9 + 1;
    puVar16 = puVar16 + 1;
  }
  D3DXMatrixMultiply((int)fVar1 + 0x80,fVar1,(undefined4 *)((int)fVar1 + 0x40));
  pfVar2 = (float *)*pfVar17;
  afStack_3a4[0] = 1.0;
  afStack_3a4[1] = 0.0;
  afStack_3a4[2] = 0.0;
  afStack_3a4[3] = 0.0;
  afStack_3a4[4] = 0.0;
  afStack_3a4[5] = 1.0;
  afStack_3a4[6] = 0.0;
  afStack_3a4[7] = 0.0;
  afStack_3a4[8] = 0.0;
  afStack_3a4[9] = 0.0;
  afStack_3a4[10] = 1.0;
  afStack_3a4[0xb] = 0.0;
  afStack_3a4[0xc] = 0.0;
  afStack_3a4[0xd] = 0.0;
  afStack_3a4[0xe] = 0.0;
  afStack_3a4[0xf] = 1.0;
  pfVar15 = afStack_3a4;
  pfVar18 = pfVar2;
  for (iVar11 = 0x10; iVar11 != 0; iVar11 = iVar11 + -1) {
    *pfVar18 = *pfVar15;
    pfVar15 = pfVar15 + 1;
    pfVar18 = pfVar18 + 1;
  }
  D3DXMatrixMultiply(pfVar2 + 0x20,pfVar2,pfVar2 + 0x10);
  DAT_00982b38 = 1;
  if (DAT_00982c08 == 0) {
    uVar8 = *(undefined4 *)(*(int *)(DAT_0093de78 + 0x44) + 0x18c);
    uVar22 = 0xf;
  }
  else {
    uVar8 = *(undefined4 *)(*(int *)(DAT_0093de78 + 0x44) + 0x18c);
    uVar22 = 0;
  }
  (**(code **)(**(int **)(DAT_0093de78 + 0x48) + 0x68))(*(int **)(DAT_0093de78 + 0x48),uVar8,uVar22)
  ;
  DAT_008fae6c = 1;
  FUN_007538d0(pfVar17,0);
  if (DAT_00982cdc == 0) {
    _DAT_00982cd4 = DAT_00982cdc;
  }
  else {
    iVar11 = DAT_009877b4 + DAT_00982cdc * 8;
    FUN_006e2ac0(DAT_009877b4,iVar11,iVar11 - DAT_009877b4 >> 3);
    FUN_006e0200();
    DAT_008fae70 = 0xffffffff;
  }
  if (0 < DAT_00901830) {
    if (DAT_008faecc == 0) {
      uVar13 = DAT_00982b9c | 0x100;
    }
    else if (DAT_00901830 == 1) {
      uVar13 = 0x2000;
    }
    else {
      uVar13 = 0x200;
    }
    FUN_00723fa0(pfVar17,uVar13);
    if (DAT_00982cdc == 0) {
      _DAT_00982cd4 = DAT_00982cdc;
    }
    else {
      iVar11 = DAT_009877b4 + DAT_00982cdc * 8;
      FUN_006e2ac0(DAT_009877b4,iVar11,iVar11 - DAT_009877b4 >> 3);
      FUN_006e0200();
      DAT_008fae70 = 0xffffffff;
    }
  }
  DAT_00903328 = 1;
  if (DAT_00903320 != 0) {
    if (DAT_00982c08 != 0) {
      (**(code **)(**(int **)(DAT_0093de78 + 0x48) + 0x68))
                (*(int **)(DAT_0093de78 + 0x48),
                 *(undefined4 *)(*(int *)(DAT_0093de78 + 0x44) + 0x18c),1);
    }
    puVar9 = (undefined4 *)param_1[0x11];
    piVar19 = (int *)0x0;
    if (((puVar9 != param_1 + 0x11) && (puVar9 != (undefined4 *)0x0)) &&
       (puVar9 != (undefined4 *)&DAT_00000004)) {
      if ((puVar9 == param_1 + 0x11) || (puVar9 == (undefined4 *)0x0)) {
        piVar19 = (int *)0x0;
      }
      else {
        piVar19 = puVar9 + -1;
      }
      iVar11 = (**(code **)(*piVar19 + 0x10))();
      if (iVar11 == 0) {
        piVar19 = (int *)FUN_00744d40(DAT_00901940);
      }
      else {
        piVar19 = (int *)FUN_00744d40(*(undefined4 *)(iVar11 + 0x94));
        DAT_00901940 = *(undefined4 *)(iVar11 + 0x94);
      }
      if (piVar19 != (int *)0x0) {
        (**(code **)(*piVar19 + 0xc))(pfVar17,0);
        if (DAT_00982cdc == 0) {
          _DAT_00982cd4 = DAT_00982cdc;
        }
        else {
          iVar11 = DAT_009877b4 + DAT_00982cdc * 8;
          FUN_006e2ac0(DAT_009877b4,iVar11,iVar11 - DAT_009877b4 >> 3);
          FUN_006e0200();
          DAT_008fae70 = 0xffffffff;
        }
      }
    }
    puVar9 = DAT_009b37cc;
    puVar16 = DAT_009b37cc;
    if (DAT_009b37cc != DAT_009b37cc + DAT_009b37d4) {
      do {
        piVar3 = (int *)*puVar16;
        if (((piVar3 != (int *)0x0) && (piVar3 != piVar19)) && (1 < piVar3[10])) {
          (**(code **)(*piVar3 + 0xc))(pfVar17,0);
          puVar9 = DAT_009b37cc;
        }
        puVar16 = puVar16 + 1;
      } while (puVar16 != puVar9 + DAT_009b37d4);
    }
    if (DAT_00982cdc == 0) {
      _DAT_00982cd4 = 0;
    }
    else {
      iVar11 = DAT_009877b4 + DAT_00982cdc * 8;
      FUN_006e2ac0(DAT_009877b4,iVar11,iVar11 - DAT_009877b4 >> 3);
      FUN_006e0200();
      DAT_008fae70 = 0xffffffff;
    }
  }
  DAT_00903328 = 1;
  FUN_006e0200();
  DAT_008fae70 = 0xffffffff;
  if (DAT_008faecc != 0) {
    FUN_006d7f70(pfVar17);
  }
  afStack_3a4[10] = 0.5;
  afStack_3a4[0xb] = 0.0;
  afStack_3a4[0xc] = 0.0;
  afStack_3a4[0xd] = 0.0;
  afStack_3a4[0xe] = 0.0;
  afStack_3a4[0xf] = -0.5;
  afStack_3a4[0x10] = 0.0;
  afStack_3a4[0x11] = 0.0;
  afStack_3a4[0x12] = 0.0;
  afStack_3a4[0x13] = 0.0;
  afStack_3a4[0x14] = 1.0;
  afStack_3a4[0x15] = 0.0;
  afStack_3a4[0x16] = 0.5004883;
  afStack_3a4[0x17] = 0.5004883;
  afStack_3a4[0x18] = 0.0;
  afStack_3a4[0x19] = 1.0;
  D3DXMatrixMultiply(auStack_22c,auStack_32c,afStack_3a4 + 10);
  fVar1 = *pfVar17;
  puVar9 = auStack_238;
  puVar16 = (undefined4 *)((int)fVar1 + 0x40);
  for (iVar11 = 0x10; iVar11 != 0; iVar11 = iVar11 + -1) {
    *puVar16 = *puVar9;
    puVar9 = puVar9 + 1;
    puVar16 = puVar16 + 1;
  }
  D3DXMatrixMultiply((int)fVar1 + 0x80,fVar1,(undefined4 *)((int)fVar1 + 0x40));
  uStack_d8 = 0xffffffff;
  if (&fStack_424 != (float *)0x0) {
    FUN_005d0370(&fStack_424,(((int)pfVar23 - (int)&fStack_424) / 0xc) * 0xc,
                 &PTR_LAB_004c5452_1_00890f10);
  }
  DAT_00982b38 = 0;
  (**(code **)(**(int **)(DAT_0093de78 + 0x48) + 0x68))
            (*(int **)(DAT_0093de78 + 0x48),*(undefined4 *)(*(int *)(DAT_0093de78 + 0x44) + 0x18c),7
            );
  DAT_00982d01 = 0;
  DAT_008fae6c = 2;
  ExceptionList = pvStack_ec;
  return;
}

