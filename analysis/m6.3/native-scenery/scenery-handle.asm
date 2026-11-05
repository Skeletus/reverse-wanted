
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00723c90 <.text+0x322c90>:
  723c90:	8b 44 24 04          	mov    0x4(%esp),%eax
  723c94:	8b 0d 64 3a 9a 00    	mov    0x9a3a64,%ecx
  723c9a:	8d 04 40             	lea    (%eax,%eax,2),%eax
  723c9d:	8d 04 41             	lea    (%ecx,%eax,2),%eax
  723ca0:	c3                   	ret
  723ca1:	cc                   	int3
  723ca2:	cc                   	int3
  723ca3:	cc                   	int3
  723ca4:	cc                   	int3
  723ca5:	cc                   	int3
  723ca6:	cc                   	int3
  723ca7:	cc                   	int3
  723ca8:	cc                   	int3
  723ca9:	cc                   	int3
  723caa:	cc                   	int3
  723cab:	cc                   	int3
  723cac:	cc                   	int3
  723cad:	cc                   	int3
  723cae:	cc                   	int3
  723caf:	cc                   	int3
  723cb0:	57                   	push   %edi
  723cb1:	8b f9                	mov    %ecx,%edi
  723cb3:	b9 00 02 00 00       	mov    $0x200,%ecx
  723cb8:	33 c0                	xor    %eax,%eax
  723cba:	f3 ab                	rep stos %eax,%es:(%edi)
  723cbc:	5f                   	pop    %edi
  723cbd:	c3                   	ret
  723cbe:	cc                   	int3
  723cbf:	cc                   	int3
  723cc0:	56                   	push   %esi
  723cc1:	8b 74 24 08          	mov    0x8(%esp),%esi
  723cc5:	d9 46 04             	flds   0x4(%esi)
  723cc8:	57                   	push   %edi
  723cc9:	e8 b2 0e 0a 00       	call   0x7c4b80
  723cce:	d9 06                	flds   (%esi)
  723cd0:	8b f8                	mov    %eax,%edi
  723cd2:	c1 ff 05             	sar    $0x5,%edi
  723cd5:	83 e7 7f             	and    $0x7f,%edi
  723cd8:	c1 e7 07             	shl    $0x7,%edi
  723cdb:	e8 a0 0e 0a 00       	call   0x7c4b80
  723ce0:	c1 f8 05             	sar    $0x5,%eax
  723ce3:	83 e0 7f             	and    $0x7f,%eax
  723ce6:	03 c7                	add    %edi,%eax
  723ce8:	5f                   	pop    %edi
  723ce9:	5e                   	pop    %esi
  723cea:	c2 04 00             	ret    $0x4
  723ced:	cc                   	int3
  723cee:	cc                   	int3
  723cef:	cc                   	int3
  723cf0:	8b 44 24 04          	mov    0x4(%esp),%eax
  723cf4:	c1 f8 03             	sar    $0x3,%eax
  723cf7:	03 c1                	add    %ecx,%eax
  723cf9:	c2 04 00             	ret    $0x4
  723cfc:	cc                   	int3
  723cfd:	cc                   	int3
  723cfe:	cc                   	int3
  723cff:	cc                   	int3
  723d00:	8b 4c 24 04          	mov    0x4(%esp),%ecx
  723d04:	83 e1 07             	and    $0x7,%ecx
  723d07:	b8 01 00 00 00       	mov    $0x1,%eax
  723d0c:	d3 e0                	shl    %cl,%eax
  723d0e:	c2 04 00             	ret    $0x4
  723d11:	cc                   	int3
  723d12:	cc                   	int3
  723d13:	cc                   	int3
  723d14:	cc                   	int3
  723d15:	cc                   	int3
  723d16:	cc                   	int3
  723d17:	cc                   	int3
  723d18:	cc                   	int3
  723d19:	cc                   	int3
  723d1a:	cc                   	int3
  723d1b:	cc                   	int3
  723d1c:	cc                   	int3
  723d1d:	cc                   	int3
  723d1e:	cc                   	int3
  723d1f:	cc                   	int3
  723d20:	56                   	push   %esi
  723d21:	8b f1                	mov    %ecx,%esi
  723d23:	e8 78 ec cd ff       	call   0x4029a0
  723d28:	8b c6                	mov    %esi,%eax
  723d2a:	5e                   	pop    %esi
  723d2b:	c3                   	ret
  723d2c:	cc                   	int3
  723d2d:	cc                   	int3
  723d2e:	cc                   	int3
  723d2f:	cc                   	int3
