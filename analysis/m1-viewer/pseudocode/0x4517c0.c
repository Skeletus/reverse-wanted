/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_010b6a8de3acfc6d946563309bbbcfa4a92415b48728eaae8a0556f4dd61ffe2
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_004517c0 at 0x4517c0
 * Full response: ..\rea\028-vlthash.json
 */

uint FUN_004517c0(uint param_1)

{
  int iVar1;
  uint in_EAX;
  byte *in_ECX;
  uint uVar2;
  uint uVar3;
  uint uVar4;
  uint uVar5;
  uint uVar6;
  uint local_4;
  
  uVar4 = 0x9e3779b9;
  uVar2 = 0x9e3779b9;
  uVar3 = param_1;
  if (0xb < param_1) {
    local_4 = param_1 / 0xc;
    do {
      iVar1 = in_ECX[4] + uVar4 + (uint)*(uint3 *)(in_ECX + 5) * 0x100;
      uVar4 = in_ECX[8] + in_EAX + (uint)*(uint3 *)(in_ECX + 9) * 0x100;
      uVar2 = ((*(int *)in_ECX - uVar4) - iVar1) + uVar2 ^ uVar4 >> 0xd;
      uVar5 = (iVar1 - uVar4) - uVar2 ^ uVar2 << 8;
      uVar4 = (uVar4 - uVar5) - uVar2 ^ uVar5 >> 0xd;
      uVar2 = (uVar2 - uVar4) - uVar5 ^ uVar4 >> 0xc;
      uVar6 = (uVar5 - uVar4) - uVar2 ^ uVar2 << 0x10;
      uVar5 = (uVar4 - uVar6) - uVar2 ^ uVar6 >> 5;
      uVar2 = (uVar2 - uVar5) - uVar6 ^ uVar5 >> 3;
      uVar4 = (uVar6 - uVar5) - uVar2 ^ uVar2 << 10;
      in_EAX = (uVar5 - uVar4) - uVar2 ^ uVar4 >> 0xf;
      in_ECX = in_ECX + 0xc;
      uVar3 = uVar3 - 0xc;
      local_4 = local_4 - 1;
    } while (local_4 != 0);
  }
  param_1 = in_EAX + param_1;
  switch(uVar3) {
  case 0xb:
    param_1 = param_1 + (uint)in_ECX[10] * 0x1000000;
  case 10:
    param_1 = param_1 + (uint)in_ECX[9] * 0x10000;
  case 9:
    param_1 = param_1 + (uint)in_ECX[8] * 0x100;
  case 8:
    uVar4 = uVar4 + (uint)in_ECX[7] * 0x1000000;
  case 7:
    uVar4 = uVar4 + (uint)in_ECX[6] * 0x10000;
  case 6:
    uVar4 = uVar4 + (uint)in_ECX[5] * 0x100;
  case 5:
    uVar4 = uVar4 + in_ECX[4];
  case 4:
    uVar2 = uVar2 + (uint)in_ECX[3] * 0x1000000;
  case 3:
    uVar2 = uVar2 + (uint)in_ECX[2] * 0x10000;
  case 2:
    uVar2 = uVar2 + (uint)in_ECX[1] * 0x100;
  case 1:
    uVar2 = uVar2 + *in_ECX;
  default:
    uVar3 = (uVar2 - param_1) - uVar4 ^ param_1 >> 0xd;
    uVar4 = (uVar4 - param_1) - uVar3 ^ uVar3 << 8;
    uVar2 = (param_1 - uVar4) - uVar3 ^ uVar4 >> 0xd;
    uVar3 = (uVar3 - uVar2) - uVar4 ^ uVar2 >> 0xc;
    uVar4 = (uVar4 - uVar2) - uVar3 ^ uVar3 << 0x10;
    uVar2 = (uVar2 - uVar4) - uVar3 ^ uVar4 >> 5;
    uVar3 = (uVar3 - uVar2) - uVar4 ^ uVar2 >> 3;
    uVar4 = (uVar4 - uVar2) - uVar3 ^ uVar3 << 10;
    return (uVar2 - uVar4) - uVar3 ^ uVar4 >> 0xf;
  }
}

