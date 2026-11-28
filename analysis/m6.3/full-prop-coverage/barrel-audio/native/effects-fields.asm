
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006a7c00 <.text+0x2a6c00>:
  6a7c00:	41                   	inc    ecx
  6a7c01:	dd d8                	fstp   st(0)
  6a7c03:	0f 85 e0 00 00 00    	jne    0x6a7ce9
  6a7c09:	8b 4e 34             	mov    ecx,DWORD PTR [esi+0x34]
  6a7c0c:	8b 44 24 28          	mov    eax,DWORD PTR [esp+0x28]
  6a7c10:	8b 11                	mov    edx,DWORD PTR [ecx]
  6a7c12:	53                   	push   ebx
  6a7c13:	57                   	push   edi
  6a7c14:	50                   	push   eax
  6a7c15:	8d 7e 50             	lea    edi,[esi+0x50]
  6a7c18:	ff 52 44             	call   DWORD PTR [edx+0x44]
  6a7c1b:	50                   	push   eax
  6a7c1c:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  6a7c20:	50                   	push   eax
  6a7c21:	8b cf                	mov    ecx,edi
  6a7c23:	e8 f8 fb ff ff       	call   0x6a7820
  6a7c28:	8b cf                	mov    ecx,edi
  6a7c2a:	e8 a1 e4 da ff       	call   0x4560d0
  6a7c2f:	8b d8                	mov    ebx,eax
  6a7c31:	85 db                	test   ebx,ebx
  6a7c33:	74 26                	je     0x6a7c5b
  6a7c35:	8b 4e 6c             	mov    ecx,DWORD PTR [esi+0x6c]
  6a7c38:	8b 56 68             	mov    edx,DWORD PTR [esi+0x68]
  6a7c3b:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  6a7c3f:	51                   	push   ecx
  6a7c40:	52                   	push   edx
  6a7c41:	50                   	push   eax
  6a7c42:	e8 99 9e d5 ff       	call   0x401ae0
  6a7c47:	d9 54 24 34          	fst    DWORD PTR [esp+0x34]
  6a7c4b:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  6a7c51:	83 c4 0c             	add    esp,0xc
  6a7c54:	df e0                	fnstsw ax
  6a7c56:	f6 c4 41             	test   ah,0x41
  6a7c59:	7a 0b                	jp     0x6a7c66
  6a7c5b:	5f                   	pop    edi
  6a7c5c:	5b                   	pop    ebx
  6a7c5d:	32 c0                	xor    al,al
  6a7c5f:	5e                   	pop    esi
  6a7c60:	83 c4 0c             	add    esp,0xc
  6a7c63:	c2 1c 00             	ret    0x1c
  6a7c66:	8b 44 24 34          	mov    eax,DWORD PTR [esp+0x34]
  6a7c6a:	55                   	push   ebp
  6a7c6b:	33 ed                	xor    ebp,ebp
  6a7c6d:	85 c0                	test   eax,eax
  6a7c6f:	74 16                	je     0x6a7c87
  6a7c71:	50                   	push   eax
  6a7c72:	e8 c9 30 d7 ff       	call   0x41ad40
  6a7c77:	83 c4 04             	add    esp,0x4
  6a7c7a:	85 c0                	test   eax,eax
  6a7c7c:	74 09                	je     0x6a7c87
  6a7c7e:	8b 10                	mov    edx,DWORD PTR [eax]
  6a7c80:	8b c8                	mov    ecx,eax
  6a7c82:	ff 52 70             	call   DWORD PTR [edx+0x70]
  6a7c85:	8b e8                	mov    ebp,eax
  6a7c87:	8b 44 24 30          	mov    eax,DWORD PTR [esp+0x30]
  6a7c8b:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  6a7c8f:	d8 08                	fmul   DWORD PTR [eax]
  6a7c91:	8b 76 34             	mov    esi,DWORD PTR [esi+0x34]
  6a7c94:	8b ce                	mov    ecx,esi
  6a7c96:	d9 5c 24 10          	fstp   DWORD PTR [esp+0x10]
  6a7c9a:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  6a7c9e:	d8 48 04             	fmul   DWORD PTR [eax+0x4]
  6a7ca1:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  6a7ca5:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  6a7ca9:	d8 48 08             	fmul   DWORD PTR [eax+0x8]
  6a7cac:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  6a7cb0:	8b 78 04             	mov    edi,DWORD PTR [eax+0x4]
  6a7cb3:	d9 5c 24 18          	fstp   DWORD PTR [esp+0x18]
  6a7cb7:	8b 16                	mov    edx,DWORD PTR [esi]
  6a7cb9:	ff 52 44             	call   DWORD PTR [edx+0x44]
  6a7cbc:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  6a7cbf:	55                   	push   ebp
  6a7cc0:	57                   	push   edi
  6a7cc1:	50                   	push   eax
  6a7cc2:	8b 06                	mov    eax,DWORD PTR [esi]
  6a7cc4:	8b ce                	mov    ecx,esi
  6a7cc6:	ff 50 70             	call   DWORD PTR [eax+0x70]
  6a7cc9:	8b 54 24 34          	mov    edx,DWORD PTR [esp+0x34]
  6a7ccd:	50                   	push   eax
  6a7cce:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  6a7cd2:	51                   	push   ecx
  6a7cd3:	52                   	push   edx
  6a7cd4:	53                   	push   ebx
  6a7cd5:	e8 56 c7 04 00       	call   0x6f4430
  6a7cda:	83 c4 1c             	add    esp,0x1c
  6a7cdd:	5d                   	pop    ebp
  6a7cde:	5f                   	pop    edi
  6a7cdf:	5b                   	pop    ebx
  6a7ce0:	b0 01                	mov    al,0x1
  6a7ce2:	5e                   	pop    esi
  6a7ce3:	83 c4 0c             	add    esp,0xc
  6a7ce6:	c2 1c 00             	ret    0x1c
  6a7ce9:	32 c0                	xor    al,al
  6a7ceb:	5e                   	pop    esi
  6a7cec:	83 c4 0c             	add    esp,0xc
  6a7cef:	c2 1c 00             	ret    0x1c
  6a7cf2:	cc                   	int3
  6a7cf3:	cc                   	int3
  6a7cf4:	cc                   	int3
  6a7cf5:	cc                   	int3
  6a7cf6:	cc                   	int3
  6a7cf7:	cc                   	int3
  6a7cf8:	cc                   	int3
  6a7cf9:	cc                   	int3
  6a7cfa:	cc                   	int3
  6a7cfb:	cc                   	int3
  6a7cfc:	cc                   	int3
  6a7cfd:	cc                   	int3
  6a7cfe:	cc                   	int3
  6a7cff:	cc                   	int3
  6a7d00:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  6a7d04:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  6a7d08:	6a 00                	push   0x0
  6a7d0a:	68 0c 96 00 71       	push   0x7100960c
  6a7d0f:	50                   	push   eax
  6a7d10:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  6a7d14:	52                   	push   edx
  6a7d15:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  6a7d19:	50                   	push   eax
  6a7d1a:	52                   	push   edx
  6a7d1b:	e8 00 fd ff ff       	call   0x6a7a20
  6a7d20:	c2 10 00             	ret    0x10
  6a7d23:	cc                   	int3
  6a7d24:	cc                   	int3
  6a7d25:	cc                   	int3
  6a7d26:	cc                   	int3
  6a7d27:	cc                   	int3
  6a7d28:	cc                   	int3
  6a7d29:	cc                   	int3
  6a7d2a:	cc                   	int3
  6a7d2b:	cc                   	int3
  6a7d2c:	cc                   	int3
  6a7d2d:	cc                   	int3
  6a7d2e:	cc                   	int3
  6a7d2f:	cc                   	int3
  6a7d30:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  6a7d34:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  6a7d38:	6a 00                	push   0x0
  6a7d3a:	68 36 73 16 e3       	push   0xe3167336
  6a7d3f:	50                   	push   eax
  6a7d40:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  6a7d44:	52                   	push   edx
  6a7d45:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  6a7d49:	50                   	push   eax
  6a7d4a:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  6a7d4e:	52                   	push   edx
  6a7d4f:	50                   	push   eax
  6a7d50:	e8 7b fe ff ff       	call   0x6a7bd0
  6a7d55:	c2 14 00             	ret    0x14
  6a7d58:	cc                   	int3
  6a7d59:	cc                   	int3
  6a7d5a:	cc                   	int3
  6a7d5b:	cc                   	int3
  6a7d5c:	cc                   	int3
  6a7d5d:	cc                   	int3
  6a7d5e:	cc                   	int3
  6a7d5f:	cc                   	int3
  6a7d60:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  6a7d64:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  6a7d68:	50                   	push   eax
  6a7d69:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  6a7d6d:	68 11 1c cb da       	push   0xdacb1c11
  6a7d72:	52                   	push   edx
  6a7d73:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  6a7d77:	50                   	push   eax
  6a7d78:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  6a7d7c:	52                   	push   edx
  6a7d7d:	50                   	push   eax
  6a7d7e:	e8 9d fc ff ff       	call   0x6a7a20
  6a7d83:	c2 14 00             	ret    0x14
  6a7d86:	cc                   	int3
  6a7d87:	cc                   	int3
  6a7d88:	cc                   	int3
  6a7d89:	cc                   	int3
  6a7d8a:	cc                   	int3
  6a7d8b:	cc                   	int3
  6a7d8c:	cc                   	int3
  6a7d8d:	cc                   	int3
  6a7d8e:	cc                   	int3
  6a7d8f:	cc                   	int3
  6a7d90:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  6a7d94:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  6a7d98:	50                   	push   eax
  6a7d99:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  6a7d9d:	68 35 57 91 18       	push   0x18915735
  6a7da2:	52                   	push   edx
  6a7da3:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  6a7da7:	50                   	push   eax
  6a7da8:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  6a7dac:	52                   	push   edx
  6a7dad:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  6a7db1:	50                   	push   eax
  6a7db2:	52                   	push   edx
  6a7db3:	e8 18 fe ff ff       	call   0x6a7bd0
  6a7db8:	c2 18 00             	ret    0x18
  6a7dbb:	cc                   	int3
  6a7dbc:	cc                   	int3
  6a7dbd:	cc                   	int3
  6a7dbe:	cc                   	int3
  6a7dbf:	cc                   	int3
  6a7dc0:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  6a7dc4:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  6a7dc8:	6a 00                	push   0x0
  6a7dca:	68 31 39 82 db       	push   0xdb823931
  6a7dcf:	50                   	push   eax
  6a7dd0:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  6a7dd4:	52                   	push   edx
  6a7dd5:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  6a7dd9:	50                   	push   eax
  6a7dda:	52                   	push   edx
  6a7ddb:	e8 40 fc ff ff       	call   0x6a7a20
  6a7de0:	c2 10 00             	ret    0x10
  6a7de3:	cc                   	int3
  6a7de4:	cc                   	int3
  6a7de5:	cc                   	int3
  6a7de6:	cc                   	int3
  6a7de7:	cc                   	int3
  6a7de8:	cc                   	int3
  6a7de9:	cc                   	int3
  6a7dea:	cc                   	int3
  6a7deb:	cc                   	int3
  6a7dec:	cc                   	int3
  6a7ded:	cc                   	int3
  6a7dee:	cc                   	int3
  6a7def:	cc                   	int3
  6a7df0:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  6a7df4:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  6a7df8:	6a 00                	push   0x0
  6a7dfa:	68 fd cd c6 d9       	push   0xd9c6cdfd
  6a7dff:	50                   	push   eax
  6a7e00:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  6a7e04:	52                   	push   edx
  6a7e05:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  6a7e09:	50                   	push   eax
  6a7e0a:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  6a7e0e:	52                   	push   edx
  6a7e0f:	50                   	push   eax
  6a7e10:	e8 bb fd ff ff       	call   0x6a7bd0
  6a7e15:	c2 14 00             	ret    0x14
  6a7e18:	cc                   	int3
  6a7e19:	cc                   	int3
  6a7e1a:	cc                   	int3
  6a7e1b:	cc                   	int3
  6a7e1c:	cc                   	int3
  6a7e1d:	cc                   	int3
  6a7e1e:	cc                   	int3
  6a7e1f:	cc                   	int3
  6a7e20:	6a ff                	push   0xffffffff
  6a7e22:	68 82 cd 87 00       	push   0x87cd82
  6a7e27:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6a7e2d:	50                   	push   eax
  6a7e2e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6a7e35:	51                   	push   ecx
  6a7e36:	56                   	push   esi
  6a7e37:	6a 00                	push   0x0
  6a7e39:	68 ec 00 00 00       	push   0xec
  6a7e3e:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6a7e43:	e8 88 ab f2 ff       	call   0x5d29d0
  6a7e48:	8b f0                	mov    esi,eax
  6a7e4a:	89 74 24 04          	mov    DWORD PTR [esp+0x4],esi
  6a7e4e:	85 f6                	test   esi,esi
  6a7e50:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  6a7e57:	00 
  6a7e58:	74 32                	je     0x6a7e8c
  6a7e5a:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  6a7e5e:	50                   	push   eax
  6a7e5f:	8b ce                	mov    ecx,esi
  6a7e61:	e8 9a 3a ff ff       	call   0x69b900
  6a7e66:	c7 06 08 b4 8a 00    	mov    DWORD PTR [esi],0x8ab408
  6a7e6c:	c7 46 08 fc b3 8a 00 	mov    DWORD PTR [esi+0x8],0x8ab3fc
  6a7e73:	c7 46 48 f8 b3 8a 00 	mov    DWORD PTR [esi+0x48],0x8ab3f8
  6a7e7a:	8b c6                	mov    eax,esi
  6a7e7c:	5e                   	pop    esi
  6a7e7d:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  6a7e81:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6a7e88:	83 c4 10             	add    esp,0x10
  6a7e8b:	c3                   	ret
  6a7e8c:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  6a7e90:	33 c0                	xor    eax,eax
  6a7e92:	5e                   	pop    esi
  6a7e93:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6a7e9a:	83 c4 10             	add    esp,0x10
  6a7e9d:	c3                   	ret
  6a7e9e:	cc                   	int3
  6a7e9f:	cc                   	int3
  6a7ea0:	56                   	push   esi
  6a7ea1:	8b f1                	mov    esi,ecx
  6a7ea3:	e8 c8 3e ff ff       	call   0x69bd70
  6a7ea8:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  6a7ead:	74 16                	je     0x6a7ec5
  6a7eaf:	85 f6                	test   esi,esi
  6a7eb1:	74 12                	je     0x6a7ec5
  6a7eb3:	6a 00                	push   0x0
  6a7eb5:	68 ec 00 00 00       	push   0xec
  6a7eba:	56                   	push   esi
  6a7ebb:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6a7ec0:	e8 ab 84 f2 ff       	call   0x5d0370
  6a7ec5:	8b c6                	mov    eax,esi
  6a7ec7:	5e                   	pop    esi
  6a7ec8:	c2 04 00             	ret    0x4
  6a7ecb:	cc                   	int3
  6a7ecc:	cc                   	int3
  6a7ecd:	cc                   	int3
  6a7ece:	cc                   	int3
  6a7ecf:	cc                   	int3
  6a7ed0:	6a ff                	push   0xffffffff
  6a7ed2:	68 a2 cd 87 00       	push   0x87cda2
  6a7ed7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6a7edd:	50                   	push   eax
  6a7ede:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6a7ee5:	51                   	push   ecx
  6a7ee6:	6a 00                	push   0x0
  6a7ee8:	68 f0 00 00 00       	push   0xf0
  6a7eed:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6a7ef2:	e8 d9 aa f2 ff       	call   0x5d29d0
  6a7ef7:	89 04 24             	mov    DWORD PTR [esp],eax
  6a7efa:	85 c0                	test   eax,eax
  6a7efc:	c7 44 24 0c 00 00 00 	mov    DWORD PTR [esp+0xc],0x0
  6a7f03:	00 
  6a7f04:	74 1b                	je     0x6a7f21
  6a7f06:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  6a7f0a:	51                   	push   ecx
  6a7f0b:	8b c8                	mov    ecx,eax
  6a7f0d:	e8 6e 3e ff ff       	call   0x69bd80
  6a7f12:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  6a7f16:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6a7f1d:	83 c4 10             	add    esp,0x10
  6a7f20:	c3                   	ret
  6a7f21:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  6a7f25:	33 c0                	xor    eax,eax
  6a7f27:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6a7f2e:	83 c4 10             	add    esp,0x10
  6a7f31:	c3                   	ret
  6a7f32:	cc                   	int3
  6a7f33:	cc                   	int3
  6a7f34:	cc                   	int3
  6a7f35:	cc                   	int3
  6a7f36:	cc                   	int3
  6a7f37:	cc                   	int3
  6a7f38:	cc                   	int3
  6a7f39:	cc                   	int3
  6a7f3a:	cc                   	int3
  6a7f3b:	cc                   	int3
  6a7f3c:	cc                   	int3
  6a7f3d:	cc                   	int3
  6a7f3e:	cc                   	int3
  6a7f3f:	cc                   	int3
  6a7f40:	56                   	push   esi
  6a7f41:	8b f1                	mov    esi,ecx
  6a7f43:	e8 b8 3e ff ff       	call   0x69be00
  6a7f48:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  6a7f4d:	74 16                	je     0x6a7f65
  6a7f4f:	85 f6                	test   esi,esi
  6a7f51:	74 12                	je     0x6a7f65
  6a7f53:	6a 00                	push   0x0
  6a7f55:	68 f0 00 00 00       	push   0xf0
  6a7f5a:	56                   	push   esi
  6a7f5b:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6a7f60:	e8 0b 84 f2 ff       	call   0x5d0370
  6a7f65:	8b c6                	mov    eax,esi
  6a7f67:	5e                   	pop    esi
  6a7f68:	c2 04 00             	ret    0x4
  6a7f6b:	cc                   	int3
  6a7f6c:	cc                   	int3
  6a7f6d:	cc                   	int3
  6a7f6e:	cc                   	int3
  6a7f6f:	cc                   	int3
  6a7f70:	83 ec 30             	sub    esp,0x30
  6a7f73:	53                   	push   ebx
  6a7f74:	8b d9                	mov    ebx,ecx
  6a7f76:	8b 83 ec 00 00 00    	mov    eax,DWORD PTR [ebx+0xec]
  6a7f7c:	85 c0                	test   eax,eax
  6a7f7e:	56                   	push   esi
  6a7f7f:	57                   	push   edi
  6a7f80:	8b 7c 24 50          	mov    edi,DWORD PTR [esp+0x50]
  6a7f84:	0f 84 2d 01 00 00    	je     0x6a80b7
  6a7f8a:	8b c8                	mov    ecx,eax
  6a7f8c:	8b 01                	mov    eax,DWORD PTR [ecx]
  6a7f8e:	ff 50 4c             	call   DWORD PTR [eax+0x4c]
  6a7f91:	83 f8 02             	cmp    eax,0x2
  6a7f94:	0f 8e 1d 01 00 00    	jle    0x6a80b7
  6a7f9a:	8b 4b 34             	mov    ecx,DWORD PTR [ebx+0x34]
  6a7f9d:	8b 11                	mov    edx,DWORD PTR [ecx]
  6a7f9f:	ff 52 54             	call   DWORD PTR [edx+0x54]
  6a7fa2:	8b f0                	mov    esi,eax
  6a7fa4:	8b 06                	mov    eax,DWORD PTR [esi]
  6a7fa6:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  6a7faa:	51                   	push   ecx
  6a7fab:	8b ce                	mov    ecx,esi
  6a7fad:	ff 50 34             	call   DWORD PTR [eax+0x34]
  6a7fb0:	8b 16                	mov    edx,DWORD PTR [esi]
  6a7fb2:	8d 44 24 18          	lea    eax,[esp+0x18]
  6a7fb6:	50                   	push   eax
  6a7fb7:	8b ce                	mov    ecx,esi
  6a7fb9:	ff 52 3c             	call   DWORD PTR [edx+0x3c]
  6a7fbc:	8b 16                	mov    edx,DWORD PTR [esi]
  6a7fbe:	8d 44 24 30          	lea    eax,[esp+0x30]
  6a7fc2:	50                   	push   eax
  6a7fc3:	8b ce                	mov    ecx,esi
  6a7fc5:	ff 52 4c             	call   DWORD PTR [edx+0x4c]
  6a7fc8:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  6a7fcc:	d8 4f 04             	fmul   DWORD PTR [edi+0x4]
  6a7fcf:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  6a7fd3:	d8 0f                	fmul   DWORD PTR [edi]
  6a7fd5:	de c1                	faddp  st(1),st
  6a7fd7:	d9 44 24 20          	fld    DWORD PTR [esp+0x20]
  6a7fdb:	d8 4f 08             	fmul   DWORD PTR [edi+0x8]
  6a7fde:	de c1                	faddp  st(1),st
  6a7fe0:	d8 1d 60 87 8f 00    	fcomp  DWORD PTR ds:0x8f8760
  6a7fe6:	df e0                	fnstsw ax
  6a7fe8:	f6 c4 41             	test   ah,0x41
  6a7feb:	0f 85 c6 00 00 00    	jne    0x6a80b7
  6a7ff1:	8b 16                	mov    edx,DWORD PTR [esi]
  6a7ff3:	8b ce                	mov    ecx,esi
  6a7ff5:	ff 52 20             	call   DWORD PTR [edx+0x20]
  6a7ff8:	d9 44 24 34          	fld    DWORD PTR [esp+0x34]
  6a7ffc:	d9 e0                	fchs
  6a7ffe:	8b 08                	mov    ecx,DWORD PTR [eax]
  6a8000:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  6a8004:	89 4c 24 0c          	mov    DWORD PTR [esp+0xc],ecx
  6a8008:	d8 c9                	fmul   st,st(1)
  6a800a:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  6a800d:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  6a8011:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  6a8014:	d8 44 24 0c          	fadd   DWORD PTR [esp+0xc]
  6a8018:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  6a801c:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  6a8020:	d8 ca                	fmul   st,st(2)
  6a8022:	8b 44 24 4c          	mov    eax,DWORD PTR [esp+0x4c]
  6a8026:	8b 54 24 40          	mov    edx,DWORD PTR [esp+0x40]
  6a802a:	6a 00                	push   0x0
  6a802c:	d8 44 24 14          	fadd   DWORD PTR [esp+0x14]
  6a8030:	68 bc 7e 04 31       	push   0x31047ebc
  6a8035:	57                   	push   edi
  6a8036:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  6a803a:	50                   	push   eax
  6a803b:	d9 c9                	fxch   st(1)
  6a803d:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  6a8041:	d8 4c 24 30          	fmul   DWORD PTR [esp+0x30]
  6a8045:	51                   	push   ecx
  6a8046:	51                   	push   ecx
  6a8047:	8b cb                	mov    ecx,ebx
  6a8049:	d8 44 24 2c          	fadd   DWORD PTR [esp+0x2c]
  6a804d:	d9 5c 24 2c          	fstp   DWORD PTR [esp+0x2c]
  6a8051:	d9 44 24 50          	fld    DWORD PTR [esp+0x50]
  6a8055:	d8 0d bc ba 8a 00    	fmul   DWORD PTR ds:0x8ababc
  6a805b:	d9 5c 24 68          	fstp   DWORD PTR [esp+0x68]
  6a805f:	d9 44 24 3c          	fld    DWORD PTR [esp+0x3c]
  6a8063:	d8 4c 24 68          	fmul   DWORD PTR [esp+0x68]
  6a8067:	d8 c1                	fadd   st,st(1)
  6a8069:	d9 5c 24 24          	fstp   DWORD PTR [esp+0x24]
  6a806d:	dd d8                	fstp   st(0)
  6a806f:	d9 44 24 40          	fld    DWORD PTR [esp+0x40]
  6a8073:	d8 4c 24 68          	fmul   DWORD PTR [esp+0x68]
  6a8077:	d8 44 24 28          	fadd   DWORD PTR [esp+0x28]
  6a807b:	d9 5c 24 28          	fstp   DWORD PTR [esp+0x28]
  6a807f:	d9 44 24 44          	fld    DWORD PTR [esp+0x44]
  6a8083:	d8 4c 24 68          	fmul   DWORD PTR [esp+0x68]
  6a8087:	d8 44 24 2c          	fadd   DWORD PTR [esp+0x2c]
  6a808b:	d9 5c 24 2c          	fstp   DWORD PTR [esp+0x2c]
  6a808f:	d9 40 04             	fld    DWORD PTR [eax+0x4]
  6a8092:	d8 4f 04             	fmul   DWORD PTR [edi+0x4]
  6a8095:	d9 40 08             	fld    DWORD PTR [eax+0x8]
  6a8098:	d8 4f 08             	fmul   DWORD PTR [edi+0x8]
  6a809b:	de c1                	faddp  st(1),st
  6a809d:	d9 00                	fld    DWORD PTR [eax]
  6a809f:	d8 0f                	fmul   DWORD PTR [edi]
  6a80a1:	de c1                	faddp  st(1),st
  6a80a3:	d9 e0                	fchs
  6a80a5:	d9 1c 24             	fstp   DWORD PTR [esp]
  6a80a8:	52                   	push   edx
  6a80a9:	e8 22 fb ff ff       	call   0x6a7bd0
  6a80ae:	5f                   	pop    edi
  6a80af:	5e                   	pop    esi
  6a80b0:	5b                   	pop    ebx
  6a80b1:	83 c4 30             	add    esp,0x30
  6a80b4:	c2 14 00             	ret    0x14
  6a80b7:	8b 44 24 4c          	mov    eax,DWORD PTR [esp+0x4c]
  6a80bb:	8b 4c 24 48          	mov    ecx,DWORD PTR [esp+0x48]
  6a80bf:	8b 54 24 44          	mov    edx,DWORD PTR [esp+0x44]
  6a80c3:	6a 00                	push   0x0
  6a80c5:	68 fd cd c6 d9       	push   0xd9c6cdfd
  6a80ca:	57                   	push   edi
  6a80cb:	50                   	push   eax
  6a80cc:	8b 44 24 50          	mov    eax,DWORD PTR [esp+0x50]
  6a80d0:	51                   	push   ecx
  6a80d1:	52                   	push   edx
  6a80d2:	50                   	push   eax
  6a80d3:	8b cb                	mov    ecx,ebx
  6a80d5:	e8 f6 fa ff ff       	call   0x6a7bd0
  6a80da:	5f                   	pop    edi
  6a80db:	5e                   	pop    esi
  6a80dc:	5b                   	pop    ebx
  6a80dd:	83 c4 30             	add    esp,0x30
  6a80e0:	c2 14 00             	ret    0x14
  6a80e3:	cc                   	int3
  6a80e4:	cc                   	int3
  6a80e5:	cc                   	int3
  6a80e6:	cc                   	int3
  6a80e7:	cc                   	int3
  6a80e8:	cc                   	int3
  6a80e9:	cc                   	int3
  6a80ea:	cc                   	int3
  6a80eb:	cc                   	int3
  6a80ec:	cc                   	int3
  6a80ed:	cc                   	int3
  6a80ee:	cc                   	int3
  6a80ef:	cc                   	int3
  6a80f0:	83 ec 30             	sub    esp,0x30
  6a80f3:	53                   	push   ebx
  6a80f4:	8b 5c 24 44          	mov    ebx,DWORD PTR [esp+0x44]
  6a80f8:	56                   	push   esi
  6a80f9:	57                   	push   edi
  6a80fa:	8b f9                	mov    edi,ecx
  6a80fc:	8b 87 ec 00 00 00    	mov    eax,DWORD PTR [edi+0xec]
  6a8102:	85 c0                	test   eax,eax
  6a8104:	0f 84 f9 00 00 00    	je     0x6a8203
  6a810a:	8b c8                	mov    ecx,eax
  6a810c:	8b 01                	mov    eax,DWORD PTR [ecx]
  6a810e:	ff 50 4c             	call   DWORD PTR [eax+0x4c]
  6a8111:	83 f8 02             	cmp    eax,0x2
  6a8114:	0f 8e e9 00 00 00    	jle    0x6a8203
  6a811a:	8b 4f 34             	mov    ecx,DWORD PTR [edi+0x34]
  6a811d:	8b 11                	mov    edx,DWORD PTR [ecx]
  6a811f:	ff 52 54             	call   DWORD PTR [edx+0x54]
  6a8122:	8b f0                	mov    esi,eax
  6a8124:	8b 06                	mov    eax,DWORD PTR [esi]
  6a8126:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  6a812a:	51                   	push   ecx
  6a812b:	8b ce                	mov    ecx,esi
  6a812d:	ff 50 34             	call   DWORD PTR [eax+0x34]
  6a8130:	8b 16                	mov    edx,DWORD PTR [esi]
  6a8132:	8d 44 24 18          	lea    eax,[esp+0x18]
  6a8136:	50                   	push   eax
  6a8137:	8b ce                	mov    ecx,esi
  6a8139:	ff 52 3c             	call   DWORD PTR [edx+0x3c]
  6a813c:	8b 16                	mov    edx,DWORD PTR [esi]
  6a813e:	8d 44 24 30          	lea    eax,[esp+0x30]
  6a8142:	50                   	push   eax
  6a8143:	8b ce                	mov    ecx,esi
  6a8145:	ff 52 4c             	call   DWORD PTR [edx+0x4c]
  6a8148:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  6a814c:	d8 4b 04             	fmul   DWORD PTR [ebx+0x4]
  6a814f:	d9 44 24 20          	fld    DWORD PTR [esp+0x20]
  6a8153:	d8 4b 08             	fmul   DWORD PTR [ebx+0x8]
  6a8156:	de c1                	faddp  st(1),st
  6a8158:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  6a815c:	d8 0b                	fmul   DWORD PTR [ebx]
  6a815e:	de c1                	faddp  st(1),st
  6a8160:	d8 1d 60 87 8f 00    	fcomp  DWORD PTR ds:0x8f8760
  6a8166:	df e0                	fnstsw ax
  6a8168:	f6 c4 41             	test   ah,0x41
  6a816b:	0f 85 92 00 00 00    	jne    0x6a8203
  6a8171:	8b 16                	mov    edx,DWORD PTR [esi]
  6a8173:	8b ce                	mov    ecx,esi
  6a8175:	ff 52 20             	call   DWORD PTR [edx+0x20]
  6a8178:	d9 44 24 34          	fld    DWORD PTR [esp+0x34]
  6a817c:	8b 08                	mov    ecx,DWORD PTR [eax]
  6a817e:	d9 e0                	fchs
  6a8180:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  6a8184:	89 4c 24 0c          	mov    DWORD PTR [esp+0xc],ecx
  6a8188:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  6a818b:	d8 c9                	fmul   st,st(1)
  6a818d:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  6a8191:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  6a8194:	d8 44 24 0c          	fadd   DWORD PTR [esp+0xc]
  6a8198:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  6a819c:	89 44 24 14          	mov    DWORD PTR [esp+0x14],eax
  6a81a0:	d8 ca                	fmul   st,st(2)
  6a81a2:	6a 00                	push   0x0
  6a81a4:	68 6a ad 03 fc       	push   0xfc03ad6a
  6a81a9:	8d 54 24 14          	lea    edx,[esp+0x14]
  6a81ad:	d8 44 24 18          	fadd   DWORD PTR [esp+0x18]
  6a81b1:	d9 5c 24 18          	fstp   DWORD PTR [esp+0x18]
  6a81b5:	d9 c9                	fxch   st(1)
  6a81b7:	d8 4c 24 28          	fmul   DWORD PTR [esp+0x28]
  6a81bb:	d8 44 24 1c          	fadd   DWORD PTR [esp+0x1c]
  6a81bf:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  6a81c3:	d9 44 24 40          	fld    DWORD PTR [esp+0x40]
  6a81c7:	d8 0d bc ba 8a 00    	fmul   DWORD PTR ds:0x8ababc
  6a81cd:	d9 5c 24 54          	fstp   DWORD PTR [esp+0x54]
  6a81d1:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  6a81d5:	d8 4c 24 54          	fmul   DWORD PTR [esp+0x54]
  6a81d9:	d8 c1                	fadd   st,st(1)
  6a81db:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  6a81df:	dd d8                	fstp   st(0)
  6a81e1:	d9 44 24 30          	fld    DWORD PTR [esp+0x30]
  6a81e5:	d8 4c 24 54          	fmul   DWORD PTR [esp+0x54]
  6a81e9:	d8 44 24 18          	fadd   DWORD PTR [esp+0x18]
  6a81ed:	d9 5c 24 18          	fstp   DWORD PTR [esp+0x18]
  6a81f1:	d9 44 24 34          	fld    DWORD PTR [esp+0x34]
  6a81f5:	d8 4c 24 54          	fmul   DWORD PTR [esp+0x54]
  6a81f9:	d8 44 24 1c          	fadd   DWORD PTR [esp+0x1c]
  6a81fd:	d9                   	.byte 0xd9
  6a81fe:	5c                   	pop    esp
  6a81ff:	24                   	.byte 0x24
