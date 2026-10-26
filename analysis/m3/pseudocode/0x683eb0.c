/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_8dcef880ab7332d37ec45bd3cd192981e9627a437749aff1b62659154b798d69
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00683eb0 at 0x683eb0
 * Full response: ..\rea\017-analyze-683eb0.json
 */

void FUN_00683eb0(void)

{
  undefined4 *puVar1;
  float fVar2;
  char cVar3;
  int iVar4;
  undefined4 *puVar5;
  undefined4 *puVar6;
  undefined4 uVar7;
  int iVar8;
  undefined4 *puVar9;
  int *piVar10;
  int *piVar11;
  undefined4 uVar12;
  undefined4 uVar13;
  undefined1 local_4c [8];
  int local_44;
  byte local_3c;
  undefined4 local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  undefined4 local_1c;
  undefined4 local_18;
  int local_14;
  undefined1 local_10;
  void *local_c;
  undefined1 *puStack_8;
  int local_4;
  
  local_4 = 0xffffffff;
  puStack_8 = &LAB_0087b740;
  local_c = ExceptionList;
  ExceptionList = &local_c;
  FUN_00455bc0(0x4a97ec8f);
  iVar4 = FUN_00456b00();
  puVar5 = (undefined4 *)FUN_00674e30();
  local_4 = 0;
  puVar6 = (undefined4 *)FUN_00674e30();
  local_4._0_1_ = 1;
  while (iVar4 != 0) {
    uVar13 = 0;
    uVar12 = 0;
    uVar7 = FUN_00455fd0(0x4a97ec8f,iVar4,0,0);
    FUN_00452380(uVar7,uVar12,uVar13);
    local_4._0_1_ = 2;
    if (local_44 == 0) {
      local_44 = FUN_006269b0(0x50);
    }
    local_4._0_1_ = 3;
    if (((*(int *)(local_44 + 0x18) != DAT_0091ddbc) && ((local_3c & 1) == 0)) &&
       (cVar3 = FUN_0066c9a0(local_4c), cVar3 != '\0')) {
      local_38 = 0;
      local_34 = 0;
      local_30 = 0;
      local_2c = 0;
      local_28 = 0;
      local_24 = 0;
      local_20 = 0;
      local_1c = 0;
      local_18 = 0;
      local_10 = 0;
      local_14 = iVar4;
      cVar3 = FUN_00678ce0(local_4c,0,0);
      if (cVar3 != '\0') {
        piVar11 = DAT_0092c4e8 + 1;
        local_10 = 1;
        iVar8 = FUN_006758b0(DAT_0092c4e8,DAT_0092c4e8[1],&local_38);
        FUN_006820a0(1);
        *piVar11 = iVar8;
        **(int **)(iVar8 + 4) = iVar8;
        iVar8 = FUN_006758b0(puVar5,puVar5[1],&local_38);
        FUN_006820a0(1);
        puVar5[1] = iVar8;
        **(int **)(iVar8 + 4) = iVar8;
      }
      FUN_0045c030();
    }
    iVar4 = FUN_00456b20(iVar4);
    local_4._0_1_ = 1;
    FUN_0045a430();
  }
  piVar11 = (int *)*DAT_0092c4e8;
  if (piVar11 != DAT_0092c4e8) {
    do {
      uVar13 = 0;
      uVar12 = 0;
      uVar7 = FUN_00455fd0(0x4a97ec8f,piVar11[0xb],0,0);
      FUN_00452380(uVar7,uVar12,uVar13);
      local_4._0_1_ = 4;
      if (local_44 == 0) {
        local_44 = FUN_006269b0(0x50);
      }
      local_4 = CONCAT31(local_4._1_3_,5);
      cVar3 = FUN_0067f950(local_4c);
      if (cVar3 != '\0') {
        local_14 = piVar11[0xb];
        local_38 = 0;
        local_34 = 0;
        local_30 = 0;
        local_2c = 0;
        local_28 = 0;
        local_24 = 0;
        local_20 = 0;
        local_1c = 0;
        local_18 = 0;
        local_10 = 0;
        cVar3 = FUN_00678ce0(local_4c,0,0);
        if (cVar3 != '\0') {
          local_10 = 1;
          iVar4 = FUN_006758b0(puVar6,puVar6[1],&local_38);
          FUN_006820a0(1);
          puVar6[1] = iVar4;
          **(int **)(iVar4 + 4) = iVar4;
          iVar4 = FUN_006758b0(puVar5,puVar5[1],&local_38);
          FUN_006820a0(1);
          puVar5[1] = iVar4;
          **(int **)(iVar4 + 4) = iVar4;
        }
        FUN_0045c030();
      }
      local_4._0_1_ = 1;
      FUN_0045a430();
      piVar11 = (int *)*piVar11;
    } while (piVar11 != DAT_0092c4e8);
  }
  piVar11 = DAT_0092c4e8;
  if (DAT_0092c4ec == 0) {
    puVar9 = (undefined4 *)*puVar6;
    *puVar6 = puVar6;
    local_4 = (uint)local_4._1_3_ << 8;
    puVar6[1] = puVar6;
    while (puVar9 != puVar6) {
      puVar1 = (undefined4 *)*puVar9;
      FUN_005d0370(puVar9,0x34,0);
      puVar9 = puVar1;
    }
    FUN_005d0370(puVar6,0x34,0);
    puVar6 = (undefined4 *)*puVar5;
    *puVar5 = puVar5;
    local_4 = 0xffffffff;
    puVar5[1] = puVar5;
    while (puVar6 != puVar5) {
      puVar9 = (undefined4 *)*puVar6;
      FUN_005d0370(puVar6,0x34,0);
      puVar6 = puVar9;
    }
  }
  else {
    FUN_006794e0(0xbf800000,&DAT_0092c578);
    FUN_006794e0(0x3f800000,&DAT_0092619c);
    piVar10 = (int *)*piVar11;
    if (piVar10 != piVar11) {
      do {
        if (DAT_009261a4 - DAT_0092c580 <= 1e-06) {
LAB_006842b4:
          fVar2 = 0.0;
        }
        else {
          fVar2 = ((float)piVar10[4] - DAT_0092c580) / (DAT_009261a4 - DAT_0092c580);
          if (1.0 <= fVar2) {
            fVar2 = 1.0;
          }
          else if (fVar2 < 0.0) goto LAB_006842b4;
        }
        piVar10[6] = (int)fVar2;
        if (DAT_0092619c - DAT_0092c578 <= 1e-06) {
LAB_00684313:
          fVar2 = 0.0;
        }
        else {
          fVar2 = ((float)piVar10[2] - DAT_0092c578) / (DAT_0092619c - DAT_0092c578);
          if (1.0 <= fVar2) {
            fVar2 = 1.0;
          }
          else if (fVar2 < 0.0) goto LAB_00684313;
        }
        piVar10[7] = (int)(1.0 - fVar2);
        if (DAT_009261a0 - DAT_0092c57c <= 1e-06) {
LAB_0068437c:
          fVar2 = 0.0;
        }
        else {
          fVar2 = ((float)piVar10[3] - DAT_0092c57c) / (DAT_009261a0 - DAT_0092c57c);
          if (1.0 <= fVar2) {
            fVar2 = 1.0;
          }
          else if (fVar2 < 0.0) goto LAB_0068437c;
        }
        piVar10[5] = (int)fVar2;
        piVar10 = (int *)*piVar10;
        piVar11 = DAT_0092c4e8;
      } while (piVar10 != DAT_0092c4e8);
    }
    for (puVar9 = (undefined4 *)*puVar6; puVar9 != puVar6; puVar9 = (undefined4 *)*puVar9) {
      if (DAT_009261a4 - DAT_0092c580 <= 1e-06) {
LAB_006843f5:
        fVar2 = 0.0;
      }
      else {
        fVar2 = ((float)puVar9[4] - DAT_0092c580) / (DAT_009261a4 - DAT_0092c580);
        if (1.0 <= fVar2) {
          fVar2 = 1.0;
        }
        else if (fVar2 < 0.0) goto LAB_006843f5;
      }
      puVar9[6] = fVar2;
      if (DAT_0092619c - DAT_0092c578 <= 1e-06) {
LAB_00684454:
        fVar2 = 0.0;
      }
      else {
        fVar2 = ((float)puVar9[2] - DAT_0092c578) / (DAT_0092619c - DAT_0092c578);
        if (1.0 <= fVar2) {
          fVar2 = 1.0;
        }
        else if (fVar2 < 0.0) goto LAB_00684454;
      }
      puVar9[7] = 1.0 - fVar2;
      if (DAT_009261a0 - DAT_0092c57c <= 1e-06) {
LAB_006844bd:
        fVar2 = 0.0;
      }
      else {
        fVar2 = ((float)puVar9[3] - DAT_0092c57c) / (DAT_009261a0 - DAT_0092c57c);
        if (1.0 <= fVar2) {
          fVar2 = 1.0;
        }
        else if (fVar2 < 0.0) goto LAB_006844bd;
      }
      puVar9[5] = fVar2;
      piVar11 = DAT_0092c4e8;
    }
    piVar10 = (int *)*piVar11;
    if (piVar10 != piVar11) {
      do {
        piVar10[8] = piVar10[5];
        piVar10[9] = piVar10[6];
        piVar10[10] = piVar10[7];
        puVar9 = (undefined4 *)*puVar6;
        if (puVar9 != puVar6) {
          do {
            if (piVar10[0xb] == puVar9[0xb]) {
              piVar10[8] = puVar9[5];
              piVar10[9] = puVar9[6];
              piVar10[10] = puVar9[7];
              break;
            }
            puVar9 = (undefined4 *)*puVar9;
          } while (puVar9 != puVar6);
        }
        piVar10 = (int *)*piVar10;
      } while (piVar10 != DAT_0092c4e8);
    }
    puVar9 = (undefined4 *)*puVar6;
    *puVar6 = puVar6;
    DAT_00926184 = 1;
    local_4 = (uint)local_4._1_3_ << 8;
    puVar6[1] = puVar6;
    while (puVar9 != puVar6) {
      puVar1 = (undefined4 *)*puVar9;
      FUN_005d0370(puVar9,0x34,0);
      puVar9 = puVar1;
    }
    FUN_005d0370(puVar6,0x34,0);
    puVar6 = (undefined4 *)*puVar5;
    *puVar5 = puVar5;
    local_4 = 0xffffffff;
    puVar5[1] = puVar5;
    while (puVar6 != puVar5) {
      puVar9 = (undefined4 *)*puVar6;
      FUN_005d0370(puVar6,0x34,0);
      puVar6 = puVar9;
    }
  }
  FUN_005d0370(puVar5,0x34,0);
  ExceptionList = local_c;
  return;
}

