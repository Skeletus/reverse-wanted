/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_aa2ef52a4e564706b8d6a2ce899b0d898878c397ca1eb10a5ad629a99f115b2b
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00455d70 at 0x455d70
 * Full response: ..\rea\043-vltfixup.json
 */

void FUN_00455d70(undefined4 param_1,undefined4 param_2,uint *param_3,int param_4,undefined4 param_5
                 )

{
  char cVar1;
  uint *puVar2;
  char *pcVar3;
  char *pcVar4;
  int iVar5;
  undefined4 *puVar6;
  undefined4 *in_ECX;
  uint uVar7;
  char *pcVar8;
  
  in_ECX[1] = param_1;
  *in_ECX = 1;
  in_ECX[2] = 0;
  in_ECX[3] = 0;
  in_ECX[6] = 0;
  in_ECX[7] = 0;
  in_ECX[8] = 0;
  in_ECX[9] = 0;
  in_ECX[10] = 0;
  in_ECX[0xd] = 0;
  *(undefined1 *)(in_ECX + 0xe) = 0;
  *(undefined1 *)((int)in_ECX + 0x39) = 0;
  for (puVar2 = param_3; puVar2 < (uint *)(param_4 + (int)param_3);
      puVar2 = (uint *)((int)puVar2 + puVar2[1])) {
    uVar7 = *puVar2;
    if (uVar7 < 0x5074724f) {
      if (uVar7 == 0x5074724e) {
        in_ECX[7] = puVar2;
      }
      else if (uVar7 == 0x4465704e) {
        in_ECX[2] = puVar2;
      }
      else if (uVar7 == 0x4578704e) {
        in_ECX[10] = puVar2;
      }
    }
    else if (uVar7 == 0x5374724e) {
      in_ECX[9] = puVar2;
    }
  }
  iVar5 = in_ECX[9];
  pcVar4 = (char *)(iVar5 + 8);
  pcVar8 = (char *)(*(int *)(iVar5 + 4) + iVar5);
  pcVar3 = pcVar4;
  while (pcVar3 < pcVar8) {
    do {
      cVar1 = *pcVar3;
      pcVar3 = pcVar3 + 1;
    } while (cVar1 != '\0');
  }
  while (pcVar4 < pcVar8) {
    do {
      cVar1 = *pcVar4;
      pcVar4 = pcVar4 + 1;
    } while (cVar1 != '\0');
  }
  in_ECX[8] = param_3;
  in_ECX[5] = *(undefined4 *)(in_ECX[2] + 8);
  iVar5 = (in_ECX[5] + *(int *)(in_ECX[10] + 8)) * 0x10;
  in_ECX[0xd] = *(int *)(in_ECX[10] + 8);
  DAT_0090dcd4 = DAT_0090dcd4 + iVar5;
  if (DAT_0090dcd0 < DAT_0090dcd4) {
    DAT_0090dcd0 = DAT_0090dcd4;
  }
  if (iVar5 == 0) {
    iVar5 = 0;
  }
  else {
    iVar5 = (*(code *)**(undefined4 **)PTR_PTR_008f7ea8)(iVar5,0);
  }
  uVar7 = 0;
  in_ECX[3] = iVar5;
  in_ECX[0xb] = in_ECX[5] * 0x10 + iVar5;
  if (in_ECX[0xd] + in_ECX[5] != 0) {
    iVar5 = 0;
    do {
      puVar6 = (undefined4 *)(in_ECX[3] + iVar5);
      if (puVar6 != (undefined4 *)0x0) {
        *puVar6 = 0;
        puVar6[1] = 0;
        puVar6[2] = 0xffffffff;
        puVar6[3] = 0;
      }
      uVar7 = uVar7 + 1;
      iVar5 = iVar5 + 0x10;
    } while (uVar7 < (uint)(in_ECX[5] + in_ECX[0xd]));
  }
  iVar5 = (in_ECX[5] + in_ECX[0xd]) * 4;
  DAT_0090dcd4 = DAT_0090dcd4 + iVar5;
  if (DAT_0090dcd0 < DAT_0090dcd4) {
    DAT_0090dcd0 = DAT_0090dcd4;
  }
  if (iVar5 == 0) {
    iVar5 = 0;
  }
  else {
    iVar5 = (*(code *)**(undefined4 **)PTR_PTR_008f7ea8)(iVar5,0);
  }
  in_ECX[4] = iVar5;
  in_ECX[0xc] = iVar5 + in_ECX[5] * 4;
  uVar7 = 0;
  if (in_ECX[5] != 0) {
    do {
      *(undefined4 *)(in_ECX[4] + uVar7 * 4) = *(undefined4 *)(in_ECX[2] + 0xc + uVar7 * 4);
      uVar7 = uVar7 + 1;
    } while (uVar7 < (uint)in_ECX[5]);
  }
  puVar6 = (undefined4 *)in_ECX[3];
  puVar6[3] = param_4;
  *puVar6 = param_3;
  puVar6[1] = param_5;
  in_ECX[6] = in_ECX[6] + 1;
  return;
}

