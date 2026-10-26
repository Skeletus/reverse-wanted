/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_bf07c63e030f28db3ee07bcace822f8d3fabbd01212ab42b7972ae57e9e7a17e
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_006af740 at 0x6af740
 * Full response: ..\rea\019-analyze-6af740.json
 */

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_006af740(float param_1)

{
  float fVar1;
  int *piVar2;
  int iVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  char cVar7;
  char cVar8;
  int iVar9;
  undefined4 uVar10;
  int iVar11;
  undefined4 uVar12;
  int *in_ECX;
  uint3 uVar13;
  float unaff_ESI;
  float10 fVar14;
  float10 fVar15;
  float10 fVar16;
  float10 fVar17;
  float fVar18;
  float fVar19;
  float fVar20;
  float fVar21;
  float fVar22;
  float fVar23;
  float fVar24;
  float fStack_3c;
  float fStack_38;
  float fStack_34;
  float fStack_18;
  
  piVar2 = (int *)in_ECX[0x44];
  if (piVar2 == (int *)0x0) {
    return;
  }
  if ((int *)in_ECX[0x45] == (int *)0x0) {
    return;
  }
  iVar9 = (**(code **)(*(int *)in_ECX[0x45] + 8))();
  if (iVar9 != 4) {
    return;
  }
  uVar10 = (**(code **)(*(int *)in_ECX[0x12] + 0xcc))();
  (**(code **)(*(int *)in_ECX[0x12] + 0x20))();
  fVar14 = (float10)(**(code **)(*in_ECX + 0x3c))();
  in_ECX[0x23] = (int)(float)fVar14;
  iVar9 = *in_ECX;
  iVar11 = (**(code **)(*piVar2 + 8))();
  uVar12 = uVar10;
  fVar18 = param_1;
  fVar14 = (float10)(**(code **)(iVar9 + 0x44))(uVar10,param_1,*(undefined1 *)(iVar11 + 0x21));
  cVar8 = (char)((uint)uVar12 >> 0x18);
  in_ECX[0x3f] = (int)(float)fVar14;
  (**(code **)(*in_ECX + 0x38))();
  (**(code **)(*in_ECX + 0x40))(uVar10,param_1);
  (**(code **)(*in_ECX + 0x48))(param_1);
  (**(code **)(*in_ECX + 0x34))();
  fVar4 = *(float *)(in_ECX[0x53] + 0x5c) * 0.10471976;
  fVar14 = (float10)FUN_0066bb00(in_ECX + 0x51,
                                 CONCAT31((int3)((uint)in_ECX[0x21] >> 8),in_ECX[0x21] != 1));
  fVar15 = (float10)FUN_00692140(0);
  fVar20 = (float)fVar15;
  FUN_00692140(1);
  iVar9 = (**(code **)(*(int *)in_ECX[0x45] + 0x4c))();
  fStack_38 = (float)iVar9 * 0.25;
  if (fStack_38 < 0.25) {
    fStack_38 = 0.25;
  }
  piVar2 = in_ECX + 0x66;
  fVar15 = (float10)FUN_00691a10(param_1);
  fStack_34 = -1.0;
  if (in_ECX[0x21] != 0) {
    fStack_34 = 1.0;
  }
  FUN_00691ac0(in_ECX[0x21]);
  fVar22 = *(float *)(in_ECX[0x58] + 0x80);
  fVar16 = (float10)FUN_00691ac0(in_ECX[0x21]);
  fVar22 = (float)(fVar16 * (float10)fVar22 * (float10)fStack_34);
  fVar1 = (float)in_ECX[0x3b] * 9.549296;
  fStack_3c = *(float *)(in_ECX[0x58] + 0x6c);
  if (0.0 < fStack_3c) {
    fVar16 = (float10)FUN_00401ae0(fVar1,*(undefined4 *)(in_ECX[0x53] + 0x5c),in_ECX[100]);
    fStack_3c = (float)(((float10)1.0 - fVar16) * (float10)fStack_3c * (float10)(float)in_ECX[0x23])
    ;
    cVar7 = (**(code **)(in_ECX[0x13] + 0x10))();
    fVar24 = fStack_3c;
    if (cVar7 != '\0') {
      fVar24 = fStack_3c * (float)fVar15;
    }
    fVar22 = (fVar24 + 1.0) * fVar22;
  }
  if ((fVar22 == 0.0) && (in_ECX[0x21] != 1)) {
    return;
  }
  iVar11 = in_ECX[0x21];
  if ((iVar11 == 0) || (iVar11 == 2)) {
    fVar24 = 800.0;
    if (iVar11 == 0) {
      fVar24 = 2400.0;
    }
    fVar24 = fVar24 * 0.10471976 + fVar4;
    if (((fVar24 < (float)in_ECX[0x3b]) || (fVar24 < (float)in_ECX[0x3d])) ||
       (0.1 <= (float)in_ECX[0x23])) {
      uVar12 = 0x3d4ccccd;
      goto LAB_006af9f7;
    }
LAB_006af98f:
    if (*piVar2 == 0) {
      *piVar2 = 2;
    }
  }
  else {
    if (iVar11 == 1) goto LAB_006af98f;
    uVar12 = 0x3e800000;
LAB_006af9f7:
    FUN_006919c0(uVar12);
  }
  fVar16 = (float10)(**(code **)(*in_ECX + 0x50))(fVar1);
  fVar24 = (float)fVar16;
  fVar16 = (float10)FUN_006a0910(fVar24,fVar1);
  if (cVar8 == '\0') {
    fVar17 = (float10)(**(code **)(*(int *)in_ECX[0x12] + 0x28))();
    if ((fVar17 <= (float10)0.0) || ((float)in_ECX[0x23] <= 0.0)) {
      fVar16 = (float10)(float)fVar16;
    }
    else {
      in_ECX[0x23] = 0x3f800000;
      fVar24 = (float)in_ECX[99] * (float)in_ECX[0x3f];
      fVar16 = (float10)0.0;
    }
  }
  fVar1 = (float)in_ECX[0x3d];
  iVar11 = in_ECX[0x21];
  fVar22 = ((unaff_ESI - fStack_34) / unaff_ESI) * fVar20 * fVar22 + fStack_34;
  in_ECX[0x3d] = (int)fVar22;
  if (((iVar11 != 1) && (*piVar2 == 0)) &&
     ((float10)0.0 < (float10)fStack_38 * fVar16 * (float10)fVar18)) {
    fVar16 = fVar16 * (float10)-1.0;
  }
  fVar23 = 0.0;
  fVar19 = 0.0;
  fVar18 = (float)((float10)fVar24 * (float10)(float)in_ECX[0x23] +
                  ((float10)1.0 - (float10)(float)in_ECX[0x23]) * fVar16);
  *(bool *)(in_ECX + 0x42) = fVar18 < 0.0;
  if (iVar11 == 1) goto LAB_006afe47;
  iVar3 = *piVar2;
  if (iVar3 == 0) {
    in_ECX[0x41] = 0;
    fVar23 = fVar18;
LAB_006afc2a:
    fVar19 = -(fVar23 * fStack_3c);
  }
  else {
    if (iVar3 == 1) {
      fVar24 = (float)in_ECX[0x3b] - fVar22;
      fVar19 = _DAT_008f8dc8;
      if ((fVar24 <= _DAT_008f8dc8) && (fVar19 = fVar24, fVar24 < -_DAT_008f8dc8)) {
        fVar19 = -_DAT_008f8dc8;
      }
      fVar24 = (fVar22 - (float)in_ECX[0x3b]) * 9.549296;
      fVar23 = _DAT_008f8d9c;
      if (((((float)in_ECX[0x41] != 0.0) && (fVar24 * (float)in_ECX[0x41] < 0.0)) &&
          (2000.0 < ABS(fVar24))) && (2000.0 < ABS((float)in_ECX[0x41]))) {
        fVar23 = _DAT_008f8d9c * 0.5;
      }
      in_ECX[0x41] = (int)fVar24;
      fVar23 = fVar23 * fVar19 * (float)fVar14;
      goto LAB_006afc2a;
    }
    if (iVar3 == 2) {
      in_ECX[0x41] = 0;
    }
  }
  if (iVar11 != 1) {
    if (*piVar2 == 0) {
      fVar24 = 1.0 / fVar4;
      fVar5 = (fVar19 + fVar18) * fVar24;
      fVar6 = 1.0 - *(float *)(in_ECX[0x58] + 0x70);
      cVar8 = FUN_00691c30();
      fVar21 = fVar20;
      if (cVar8 != '\0') {
        fVar14 = (float10)FUN_00401d10(fVar20);
        fVar24 = (float)(((float10)1.0 - (float10)fVar6) * fVar14 * fVar14 * (float10)0.05 +
                        (float10)fVar24);
      }
      cVar8 = FUN_00691c10();
      if (cVar8 == '\0') {
        fVar14 = (float10)fVar24;
        fVar20 = fVar21;
      }
      else {
        fVar14 = (float10)FUN_00401d10(fVar20);
        fVar14 = fVar14 * fVar14 * (float10)fVar6 * (float10)0.05 + (float10)fVar24;
        fVar20 = fVar21;
      }
      fVar22 = (float)((float10)(fVar5 - (fVar22 - fVar1) / fStack_18) / fVar14);
      fVar14 = (float10)FUN_00401da0(fVar22,0);
      fVar23 = (float)(fVar14 + (float10)fVar23);
      fVar19 = fVar19 - fVar22 * fStack_3c;
    }
    if (iVar11 != 1) {
      if ((*piVar2 == 0) && (0 < (int)(float)fVar15)) {
        fVar14 = (float10)FUN_006922c0();
        if ((((float)in_ECX[0x23] <= 0.2) ||
            (((float10)fStack_38 * fVar14 <= (float10)0.1 || (2 < in_ECX[0x21])))) ||
           (0.0 <= (float)in_ECX[0x3d] - (float)in_ECX[0x3b])) {
          fVar14 = (float10)FUN_00402060(((float)in_ECX[0x3d] - (float)in_ECX[0x3b]) * _DAT_008f8d9c
                                         ,-ABS(fVar18),ABS(fVar18));
          fVar19 = (float)(fVar14 + (float10)fVar19);
        }
        else {
          in_ECX[0x3d] = in_ECX[0x3b];
          FUN_00692380((float)in_ECX[0x3b] / fVar20);
        }
      }
      if ((((in_ECX[0x21] == 2) || (in_ECX[0x21] == 0)) &&
          (fVar22 = fVar19 + fVar18, fVar19 < fVar18)) && (fVar22 < 0.0)) {
        fVar14 = (float10)FUN_00478d00(fVar22 * 1000.0);
        fVar19 = (float)(fVar14 * (float10)*(float *)(in_ECX[0x58] + 0x74) * (float10)fVar22 +
                        (float10)fVar19);
      }
    }
  }
LAB_006afe47:
  if (0.0 < (float)in_ECX[0x6a]) {
    fVar14 = (float10)FUN_006e8de0();
    fVar14 = (float10)(float)in_ECX[0x6a] - fVar14;
    if (fVar14 < (float10)0.0 == (fVar14 == (float10)0.0)) {
      fVar14 = (float10)fsin(fVar14 * (float10)75.398224);
      in_ECX[0x3b] = (int)(float)((fVar14 * (float10)0.5 + (float10)1.0) *
                                 (float10)(float)in_ECX[0x3b]);
    }
    else {
      in_ECX[0x6a] = 0;
      (**(code **)(in_ECX[0x1e] + 8))();
    }
  }
  if (((in_ECX[0x21] != 1) && (0.0 < (float)in_ECX[0x23])) &&
     ((in_ECX[0x21] < 3 && ((*piVar2 == 0 && (fVar19 * fVar18 < 0.0)))))) {
    fVar14 = (float10)FUN_00401ae0(iVar9,*(undefined4 *)(in_ECX[0x53] + 0x5c),in_ECX[100]);
    fVar14 = (float10)1.0 -
             (float10)*(float *)(in_ECX[0x58] + 0x74) * (float10)(float)in_ECX[0x23] *
             ((float10)1.0 - fVar14 * (float10)(float)in_ECX[0x23]);
    fVar19 = (float)(fVar14 * fVar14 * (float10)fVar19);
  }
  fVar18 = (fVar19 + fVar18) / fVar4;
  in_ECX[0x3c] = (int)fVar18;
  fVar14 = (float10)FUN_00401d70(fVar18 * fStack_18 + (float)in_ECX[0x3b],fStack_34,unaff_ESI);
  in_ECX[0x3b] = (int)(float)fVar14;
  if (fVar20 != 0.0) {
    FUN_00692690(unaff_ESI / fVar20);
  }
  if ((unaff_ESI < (float)in_ECX[0x3d]) && (fVar20 != 0.0)) {
    if (0.0 < fVar23 * fVar20) {
      fVar23 = 0.0;
    }
    in_ECX[0x3d] = (int)unaff_ESI;
    FUN_00692380(unaff_ESI / fVar20);
  }
  if ((0.0 < fVar23) && ((int *)in_ECX[0x46] != (int *)0x0)) {
    fVar14 = (float10)(**(code **)(*(int *)in_ECX[0x46] + 4))();
    fVar23 = (float)((fVar14 * (float10)0.5 + (float10)1.0) * (float10)fVar23);
  }
  fVar14 = (float10)FUN_00691af0(in_ECX[0x21]);
  in_ECX[0x20] = (int)(float)(fVar14 * (float10)fVar23 * (float10)fVar20);
  cVar8 = (**(code **)(*in_ECX + 0x2c))();
  uVar13 = (uint3)((uint)iVar11 >> 8);
  if ((cVar8 == '\0') && (*piVar2 != 2)) {
    iVar9 = (uint)uVar13 << 8;
  }
  else {
    iVar9 = CONCAT31(uVar13,1);
  }
  uVar12 = (**(code **)(in_ECX[0x13] + 4))
                     (fStack_18,in_ECX[0x60],(float)in_ECX[0x3b] * 9.549296,fVar4);
  fVar14 = (float10)FUN_006927a0(iVar9,uVar12);
  in_ECX[0x60] = (int)(float)fVar14;
  if ((*piVar2 == 0) && (cVar8 = (**(code **)(*(int *)in_ECX[0x12] + 0x20))(), cVar8 == '\0')) {
    iVar9 = (**(code **)(*in_ECX + 0x4c))(in_ECX[0x21],(float)in_ECX[0x3d] * 9.549296);
    in_ECX[0x62] = iVar9;
    return;
  }
  in_ECX[0x62] = 0;
  return;
}

