/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_ddffdef40d3e7b36cde9e11d753c0b02affda8cd41b2874d3370827ab5c94d15
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_00453890 at 0x453890
 * Full response: ..\rea\056-vltarrayitem.json
 */

int FUN_00453890(uint param_1)

{
  int in_ECX;
  
  if (*(ushort *)(in_ECX + 2) <= param_1) {
    return 0;
  }
  if (*(ushort *)(in_ECX + 4) == 0) {
    return *(int *)(((*(ushort *)(in_ECX + 6) & 0x8000) >> 0xc) + in_ECX + 8 + param_1 * 4);
  }
  return *(ushort *)(in_ECX + 4) * param_1 + 8 +
         ((*(ushort *)(in_ECX + 6) & 0x8000) >> 0xc) + in_ECX;
}

