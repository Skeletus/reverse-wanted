
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00723c90 <.text+0x322c90>:
  723c90:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  723c94:	8b 0d 64 3a 9a 00    	mov    ecx,DWORD PTR ds:0x9a3a64
  723c9a:	8d 04 40             	lea    eax,[eax+eax*2]
  723c9d:	8d 04 41             	lea    eax,[ecx+eax*2]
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
  723cb0:	57                   	push   edi
  723cb1:	8b f9                	mov    edi,ecx
  723cb3:	b9 00 02 00 00       	mov    ecx,0x200
  723cb8:	33 c0                	xor    eax,eax
  723cba:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  723cbc:	5f                   	pop    edi
  723cbd:	c3                   	ret
  723cbe:	cc                   	int3
  723cbf:	cc                   	int3
  723cc0:	56                   	push   esi
  723cc1:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  723cc5:	d9 46 04             	fld    DWORD PTR [esi+0x4]
  723cc8:	57                   	push   edi
  723cc9:	e8 b2 0e 0a 00       	call   0x7c4b80
  723cce:	d9 06                	fld    DWORD PTR [esi]
  723cd0:	8b f8                	mov    edi,eax
  723cd2:	c1 ff 05             	sar    edi,0x5
  723cd5:	83 e7 7f             	and    edi,0x7f
  723cd8:	c1 e7 07             	shl    edi,0x7
  723cdb:	e8 a0 0e 0a 00       	call   0x7c4b80
  723ce0:	c1 f8 05             	sar    eax,0x5
  723ce3:	83 e0 7f             	and    eax,0x7f
  723ce6:	03 c7                	add    eax,edi
  723ce8:	5f                   	pop    edi
  723ce9:	5e                   	pop    esi
  723cea:	c2 04 00             	ret    0x4
  723ced:	cc                   	int3
  723cee:	cc                   	int3
  723cef:	cc                   	int3
  723cf0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  723cf4:	c1 f8 03             	sar    eax,0x3
  723cf7:	03 c1                	add    eax,ecx
  723cf9:	c2 04 00             	ret    0x4
  723cfc:	cc                   	int3
  723cfd:	cc                   	int3
  723cfe:	cc                   	int3
  723cff:	cc                   	int3
  723d00:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  723d04:	83 e1 07             	and    ecx,0x7
  723d07:	b8 01 00 00 00       	mov    eax,0x1
  723d0c:	d3 e0                	shl    eax,cl
  723d0e:	c2 04 00             	ret    0x4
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
  723d20:	56                   	push   esi
  723d21:	8b f1                	mov    esi,ecx
  723d23:	e8 78 ec cd ff       	call   0x4029a0
  723d28:	8b c6                	mov    eax,esi
  723d2a:	5e                   	pop    esi
  723d2b:	c3                   	ret
  723d2c:	cc                   	int3
  723d2d:	cc                   	int3
  723d2e:	cc                   	int3
  723d2f:	cc                   	int3
  723d30:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  723d34:	8b 08                	mov    ecx,DWORD PTR [eax]
  723d36:	33 c0                	xor    eax,eax
  723d38:	81 f9 09 41 03 00    	cmp    ecx,0x34109
  723d3e:	75 29                	jne    0x723d69
  723d40:	57                   	push   edi
  723d41:	b9 00 04 00 00       	mov    ecx,0x400
  723d46:	bf 60 21 90 00       	mov    edi,0x902160
  723d4b:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  723d4d:	b8 4c b2 9a 00       	mov    eax,0x9ab24c
  723d52:	a3 4c b2 9a 00       	mov    ds:0x9ab24c,eax
  723d57:	a3 50 b2 9a 00       	mov    ds:0x9ab250,eax
  723d5c:	c6 05 60 21 90 00 01 	mov    BYTE PTR ds:0x902160,0x1
  723d63:	b8 01 00 00 00       	mov    eax,0x1
  723d68:	5f                   	pop    edi
  723d69:	c3                   	ret
  723d6a:	cc                   	int3
  723d6b:	cc                   	int3
  723d6c:	cc                   	int3
  723d6d:	cc                   	int3
  723d6e:	cc                   	int3
  723d6f:	cc                   	int3
  723d70:	c3                   	ret
  723d71:	cc                   	int3
  723d72:	cc                   	int3
  723d73:	cc                   	int3
  723d74:	cc                   	int3
  723d75:	cc                   	int3
  723d76:	cc                   	int3
  723d77:	cc                   	int3
  723d78:	cc                   	int3
  723d79:	cc                   	int3
  723d7a:	cc                   	int3
  723d7b:	cc                   	int3
  723d7c:	cc                   	int3
  723d7d:	cc                   	int3
  723d7e:	cc                   	int3
  723d7f:	cc                   	int3
  723d80:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  723d84:	8b 04 85 b0 3b 9a 00 	mov    eax,DWORD PTR [eax*4+0x9a3bb0]
  723d8b:	85 c0                	test   eax,eax
  723d8d:	74 04                	je     0x723d93
  723d8f:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  723d92:	c3                   	ret
  723d93:	33 c0                	xor    eax,eax
  723d95:	c3                   	ret
  723d96:	cc                   	int3
  723d97:	cc                   	int3
  723d98:	cc                   	int3
  723d99:	cc                   	int3
  723d9a:	cc                   	int3
  723d9b:	cc                   	int3
  723d9c:	cc                   	int3
  723d9d:	cc                   	int3
  723d9e:	cc                   	int3
  723d9f:	cc                   	int3
  723da0:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  723da4:	33 c0                	xor    eax,eax
  723da6:	8d 4a 28             	lea    ecx,[edx+0x28]
  723da9:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  723db0:	83 39 00             	cmp    DWORD PTR [ecx],0x0
  723db3:	75 0f                	jne    0x723dc4
  723db5:	40                   	inc    eax
  723db6:	83 c1 04             	add    ecx,0x4
  723db9:	83 f8 04             	cmp    eax,0x4
  723dbc:	7c f2                	jl     0x723db0
  723dbe:	b8 54 2a 8b 00       	mov    eax,0x8b2a54
  723dc3:	c3                   	ret
  723dc4:	8b 4c 82 28          	mov    ecx,DWORD PTR [edx+eax*4+0x28]
  723dc8:	e9 93 79 dd ff       	jmp    0x4fb760
  723dcd:	cc                   	int3
  723dce:	cc                   	int3
  723dcf:	cc                   	int3
  723dd0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  723dd4:	8b 04 85 b0 3b 9a 00 	mov    eax,DWORD PTR [eax*4+0x9a3bb0]
  723ddb:	85 c0                	test   eax,eax
  723ddd:	74 1d                	je     0x723dfc
  723ddf:	8b                   	.byte 0x8b
