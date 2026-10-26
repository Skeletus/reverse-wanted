/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_31b5f1e0a847421e926bb78499bf29172eedd6ea2849b8ad07a00e4367522f1b
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_0072c070 at 0x72c070
 * Full response: ..\rea\002-trackstream-init.json
 */

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_0072c070(undefined4 param_1,char param_2)

{
  int iVar1;
  undefined4 *puVar2;
  int iVar3;
  int iVar4;
  undefined4 *puVar5;
  int *in_ECX;
  bool bVar6;
  
  bVar6 = (char)in_ECX[0x2c] != param_2;
  if (bVar6) {
    *(char *)(in_ECX + 0x2c) = param_2;
  }
  iVar3 = FUN_00460dd0(in_ECX + 0x1c,param_1);
  if (iVar3 == 0) {
    if (!bVar6) goto LAB_0072c0ba;
  }
  else {
    FUN_00460c70(in_ECX + 0x1c,param_1);
  }
  FUN_00727da0();
LAB_0072c0ba:
  if (*(char *)((int)in_ECX + 0xb1) != '\0') {
    FUN_00661c80();
  }
  FUN_00727c40();
  *(undefined1 *)(in_ECX + 0x37) = 0;
  *(undefined1 *)((int)in_ECX + 0xdd) = 0;
  iVar3 = 0;
  *(undefined1 *)(in_ECX + 0x50) = 0;
  *(undefined1 *)((int)in_ECX + 0x141) = 0;
  *(undefined2 *)(in_ECX + 0x38) = 0;
  in_ECX[0x39] = 0;
  *(undefined1 *)(in_ECX + 0x41) = 0;
  in_ECX[0x42] = 0;
  in_ECX[0x43] = 0;
  in_ECX[0x44] = 0;
  *(undefined1 *)(in_ECX + 0x45) = 0;
  in_ECX[0x46] = 0;
  in_ECX[0x47] = 0;
  in_ECX[0x48] = 0;
  *(undefined2 *)(in_ECX + 0x51) = 0;
  in_ECX[0x52] = 0;
  *(undefined1 *)(in_ECX + 0x5a) = 0;
  in_ECX[0x5b] = 0;
  in_ECX[0x5c] = 0;
  in_ECX[0x5d] = 0;
  *(undefined1 *)(in_ECX + 0x5e) = 0;
  in_ECX[0x5f] = 0;
  in_ECX[0x60] = 0;
  in_ECX[0x61] = 0;
  _param_2 = 0;
  if (in_ECX[1] < 1) {
    _DAT_009a3a2c = 0;
    return;
  }
  do {
    iVar1 = *in_ECX;
    iVar4 = FUN_00724360((int)*(short *)(iVar1 + 8 + iVar3),&DAT_008a87a4);
    puVar5 = DAT_009a3b50;
    if ((DAT_00903164 <= iVar4 % 100) && (iVar4 % 100 < DAT_00903164 * 2)) {
      iVar4 = iVar4 - DAT_00903164;
    }
    for (; puVar2 = DAT_009a3b58, (undefined4 **)puVar5 != &DAT_009a3b50;
        puVar5 = (undefined4 *)*puVar5) {
      if (*(short *)(puVar5 + 2) == iVar4) goto LAB_0072c1e4;
    }
    while (puVar5 = puVar2, (undefined4 **)puVar5 != &DAT_009a3b58) {
      if (*(short *)(puVar5 + 2) == iVar4) goto LAB_0072c1e4;
      puVar2 = (undefined4 *)*puVar5;
    }
    puVar5 = (undefined4 *)0x0;
LAB_0072c1e4:
    *(undefined4 **)(iVar1 + iVar3 + 0x58) = puVar5;
    _param_2 = _param_2 + 1;
    iVar3 = iVar3 + 0x5c;
    if (in_ECX[1] <= _param_2) {
      _DAT_009a3a2c = 0;
      return;
    }
  } while( true );
}

