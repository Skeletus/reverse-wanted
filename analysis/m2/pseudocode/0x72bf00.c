/* Ghidra decompiler output; not original source or buildable reconstruction.
 * Evidence: ev_d26782fb757dc6e042f62606a0bf1f2309a57dedb536ca33d918c08f9914a326
 * Target SHA256: 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c
 * Original function identity: FUN_0072bf00 at 0x72bf00
 * Full response: ..\rea\021-section-handler.json
 */

undefined4 FUN_0072bf00(int *param_1)

{
  int iVar1;
  undefined4 *in_ECX;
  
  iVar1 = *param_1;
  if (iVar1 == 0x34110) {
    FUN_00728730();
    *in_ECX = 0;
    in_ECX[1] = 0;
    return 1;
  }
  if (iVar1 == 0x34113) {
    in_ECX[2] = 0;
    in_ECX[3] = 0;
    return 1;
  }
  if (iVar1 == 0x34111) {
    in_ECX[4] = 0;
    return 1;
  }
  if (iVar1 == 0x34112) {
    in_ECX[6] = 0;
    in_ECX[5] = 0;
    return 1;
  }
  return 0;
}

