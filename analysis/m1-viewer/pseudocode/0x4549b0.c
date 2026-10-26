/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_7b8689e0ea5df972c2366a1bd8cbe6a3218fc32476c04242413788aa8c51830b
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_004549b0 at 0x4549b0
 * Full response: ..\rea\026-attribhash.json
 */

undefined4 FUN_004549b0(char *param_1)

{
  char *pcVar1;
  char cVar2;
  int iVar3;
  undefined4 uVar4;
  char *pcVar5;
  char local_100 [256];
  
  pcVar5 = local_100;
  cVar2 = *param_1;
  while (cVar2 != '\0') {
    iVar3 = _tolower((int)cVar2);
    *pcVar5 = (char)iVar3;
    pcVar1 = param_1 + 1;
    pcVar5 = pcVar5 + 1;
    param_1 = param_1 + 1;
    cVar2 = *pcVar1;
  }
  *pcVar5 = '\0';
  pcVar5 = local_100;
  if (local_100[0] != '\0') {
    do {
      cVar2 = *pcVar5;
      pcVar5 = pcVar5 + 1;
    } while (cVar2 != '\0');
    uVar4 = FUN_004517c0((int)pcVar5 - (int)(local_100 + 1));
    return uVar4;
  }
  return 0;
}

