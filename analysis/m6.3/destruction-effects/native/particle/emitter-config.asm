
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00503af0 <.text+0x102af0>:
  503af0:	6a ff                	push   0xffffffff
  503af2:	68 48 de 86 00       	push   0x86de48
  503af7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  503afd:	50                   	push   eax
  503afe:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  503b05:	51                   	push   ecx
  503b06:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  503b0a:	56                   	push   esi
  503b0b:	57                   	push   edi
  503b0c:	6a 00                	push   0x0
  503b0e:	6a 00                	push   0x0
  503b10:	8b f1                	mov    esi,ecx
  503b12:	50                   	push   eax
  503b13:	89 74 24 14          	mov    DWORD PTR [esp+0x14],esi
  503b17:	e8 34 9c ff ff       	call   0x4fd750
  503b1c:	33 c0                	xor    eax,eax
  503b1e:	b9 10 00 00 00       	mov    ecx,0x10
  503b23:	8d 7e 20             	lea    edi,[esi+0x20]
  503b26:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  503b28:	b9 10 00 00 00       	mov    ecx,0x10
  503b2d:	8d 7e 60             	lea    edi,[esi+0x60]
  503b30:	f3 ab                	rep stos DWORD PTR es:[edi],eax
  503b32:	8b ce                	mov    ecx,esi
  503b34:	c7 44 24 14 00 00 00 	mov    DWORD PTR [esp+0x14],0x0
  503b3b:	00 
  503b3c:	e8 9f aa ff ff       	call   0x4fe5e0
  503b41:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  503b45:	5f                   	pop    edi
  503b46:	8b c6                	mov    eax,esi
  503b48:	5e                   	pop    esi
  503b49:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  503b50:	83 c4 10             	add    esp,0x10
  503b53:	c2 04 00             	ret    0x4
  503b56:	cc                   	int3
  503b57:	cc                   	int3
  503b58:	cc                   	int3
  503b59:	cc                   	int3
  503b5a:	cc                   	int3
  503b5b:	cc                   	int3
  503b5c:	cc                   	int3
  503b5d:	cc                   	int3
  503b5e:	cc                   	int3
  503b5f:	cc                   	int3
  503b60:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  503b63:	8d 51 08             	lea    edx,[ecx+0x8]
  503b66:	53                   	push   ebx
  503b67:	32 db                	xor    bl,bl
  503b69:	3b c2                	cmp    eax,edx
  503b6b:	74 2e                	je     0x503b9b
  503b6d:	56                   	push   esi
  503b6e:	8b ff                	mov    edi,edi
  503b70:	8a 4c 24 0c          	mov    cl,BYTE PTR [esp+0xc]
  503b74:	84 c9                	test   cl,cl
  503b76:	75 18                	jne    0x503b90
  503b78:	8b 48 7c             	mov    ecx,DWORD PTR [eax+0x7c]
  503b7b:	8b 71 04             	mov    esi,DWORD PTR [ecx+0x4]
  503b7e:	85 f6                	test   esi,esi
  503b80:	74 12                	je     0x503b94
  503b82:	8b 49 08             	mov    ecx,DWORD PTR [ecx+0x8]
  503b85:	80 b9 12 01 00 00 00 	cmp    BYTE PTR [ecx+0x112],0x0
  503b8c:	74 06                	je     0x503b94
  503b8e:	b3 01                	mov    bl,0x1
  503b90:	83 48 18 01          	or     DWORD PTR [eax+0x18],0x1
  503b94:	8b 00                	mov    eax,DWORD PTR [eax]
  503b96:	3b c2                	cmp    eax,edx
  503b98:	75 d6                	jne    0x503b70
  503b9a:	5e                   	pop    esi
  503b9b:	8a 44 24 08          	mov    al,BYTE PTR [esp+0x8]
  503b9f:	84 c0                	test   al,al
  503ba1:	75 0a                	jne    0x503bad
  503ba3:	84 db                	test   bl,bl
  503ba5:	75 06                	jne    0x503bad
  503ba7:	33 c0                	xor    eax,eax
  503ba9:	5b                   	pop    ebx
  503baa:	c2 04 00             	ret    0x4
  503bad:	b8 01 00 00 00       	mov    eax,0x1
  503bb2:	5b                   	pop    ebx
  503bb3:	c2 04 00             	ret    0x4
  503bb6:	cc                   	int3
  503bb7:	cc                   	int3
  503bb8:	cc                   	int3
  503bb9:	cc                   	int3
  503bba:	cc                   	int3
  503bbb:	cc                   	int3
  503bbc:	cc                   	int3
  503bbd:	cc                   	int3
  503bbe:	cc                   	int3
  503bbf:	cc                   	int3
  503bc0:	53                   	push   ebx
  503bc1:	8b 5c 24 08          	mov    ebx,DWORD PTR [esp+0x8]
  503bc5:	56                   	push   esi
  503bc6:	57                   	push   edi
  503bc7:	8b f1                	mov    esi,ecx
  503bc9:	8d 46 20             	lea    eax,[esi+0x20]
  503bcc:	53                   	push   ebx
  503bcd:	50                   	push   eax
  503bce:	e8 0d 14 f4 ff       	call   0x444fe0
  503bd3:	8d 7e 08             	lea    edi,[esi+0x8]
  503bd6:	8b 37                	mov    esi,DWORD PTR [edi]
  503bd8:	83 c4 08             	add    esp,0x8
  503bdb:	3b f7                	cmp    esi,edi
  503bdd:	74 14                	je     0x503bf3
  503bdf:	90                   	nop
  503be0:	8d 4e 20             	lea    ecx,[esi+0x20]
  503be3:	53                   	push   ebx
  503be4:	51                   	push   ecx
  503be5:	e8 f6 13 f4 ff       	call   0x444fe0
  503bea:	8b 36                	mov    esi,DWORD PTR [esi]
  503bec:	83 c4 08             	add    esp,0x8
  503bef:	3b f7                	cmp    esi,edi
  503bf1:	75 ed                	jne    0x503be0
  503bf3:	5f                   	pop    edi
  503bf4:	5e                   	pop    esi
  503bf5:	5b                   	pop    ebx
  503bf6:	c2 04 00             	ret    0x4
  503bf9:	cc                   	int3
  503bfa:	cc                   	int3
  503bfb:	cc                   	int3
  503bfc:	cc                   	int3
  503bfd:	cc                   	int3
  503bfe:	cc                   	int3
  503bff:	cc                   	int3
  503c00:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  503c03:	8d 51 08             	lea    edx,[ecx+0x8]
  503c06:	3b c2                	cmp    eax,edx
  503c08:	74 20                	je     0x503c2a
  503c0a:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  503c0e:	56                   	push   esi
  503c0f:	90                   	nop
  503c10:	d9 41 04             	fld    DWORD PTR [ecx+0x4]
  503c13:	8b 31                	mov    esi,DWORD PTR [ecx]
  503c15:	d9 41 08             	fld    DWORD PTR [ecx+0x8]
  503c18:	89 70 60             	mov    DWORD PTR [eax+0x60],esi
  503c1b:	d9 c9                	fxch   st(1)
  503c1d:	d9 58 64             	fstp   DWORD PTR [eax+0x64]
  503c20:	d9 58 68             	fstp   DWORD PTR [eax+0x68]
  503c23:	8b 00                	mov    eax,DWORD PTR [eax]
  503c25:	3b c2                	cmp    eax,edx
  503c27:	75 e7                	jne    0x503c10
  503c29:	5e                   	pop    esi
  503c2a:	c2 04 00             	ret    0x4
  503c2d:	cc                   	int3
  503c2e:	cc                   	int3
  503c2f:	cc                   	int3
  503c30:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  503c33:	8d 51 08             	lea    edx,[ecx+0x8]
  503c36:	3b c2                	cmp    eax,edx
  503c38:	74 10                	je     0x503c4a
  503c3a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  503c40:	83 48 18 10          	or     DWORD PTR [eax+0x18],0x10
  503c44:	8b 00                	mov    eax,DWORD PTR [eax]
  503c46:	3b c2                	cmp    eax,edx
  503c48:	75 f6                	jne    0x503c40
  503c4a:	83 49 18 10          	or     DWORD PTR [ecx+0x18],0x10
  503c4e:	c3                   	ret
  503c4f:	cc                   	int3
  503c50:	8b 41 08             	mov    eax,DWORD PTR [ecx+0x8]
  503c53:	8d 51 08             	lea    edx,[ecx+0x8]
  503c56:	3b c2                	cmp    eax,edx
  503c58:	74 10                	je     0x503c6a
  503c5a:	8d 9b 00 00 00 00    	lea    ebx,[ebx+0x0]
  503c60:	83 60 18 ef          	and    DWORD PTR [eax+0x18],0xffffffef
  503c64:	8b 00                	mov    eax,DWORD PTR [eax]
  503c66:	3b c2                	cmp    eax,edx
  503c68:	75 f6                	jne    0x503c60
  503c6a:	83 61 18 ef          	and    DWORD PTR [ecx+0x18],0xffffffef
  503c6e:	c3                   	ret
  503c6f:	cc                   	int3
  503c70:	c3                   	ret
  503c71:	cc                   	int3
  503c72:	cc                   	int3
  503c73:	cc                   	int3
  503c74:	cc                   	int3
  503c75:	cc                   	int3
  503c76:	cc                   	int3
  503c77:	cc                   	int3
  503c78:	cc                   	int3
  503c79:	cc                   	int3
  503c7a:	cc                   	int3
  503c7b:	cc                   	int3
  503c7c:	cc                   	int3
  503c7d:	cc                   	int3
  503c7e:	cc                   	int3
  503c7f:	cc                   	int3
  503c80:	53                   	push   ebx
  503c81:	56                   	push   esi
  503c82:	8b 74 24 0c          	mov    esi,DWORD PTR [esp+0xc]
  503c86:	57                   	push   edi
  503c87:	8b f9                	mov    edi,ecx
  503c89:	8d 9f 78 03 00 00    	lea    ebx,[edi+0x378]
  503c8f:	56                   	push   esi
  503c90:	8b cb                	mov    ecx,ebx
  503c92:	e8 09 97 f5 ff       	call   0x45d3a0
  503c97:	85 c0                	test   eax,eax
  503c99:	75 24                	jne    0x503cbf
  503c9b:	8b 43 04             	mov    eax,DWORD PTR [ebx+0x4]
  503c9e:	89 30                	mov    DWORD PTR [eax],esi
  503ca0:	89 73 04             	mov    DWORD PTR [ebx+0x4],esi
  503ca3:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  503ca6:	89 1e                	mov    DWORD PTR [esi],ebx
  503ca8:	ff 87 90 03 00 00    	inc    DWORD PTR [edi+0x390]
  503cae:	8b 46 70             	mov    eax,DWORD PTR [esi+0x70]
  503cb1:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  503cb4:	e8 87 ec f4 ff       	call   0x452940
  503cb9:	01 87 94 03 00 00    	add    DWORD PTR [edi+0x394],eax
  503cbf:	5f                   	pop    edi
  503cc0:	5e                   	pop    esi
  503cc1:	5b                   	pop    ebx
  503cc2:	c2 04 00             	ret    0x4
  503cc5:	cc                   	int3
  503cc6:	cc                   	int3
  503cc7:	cc                   	int3
  503cc8:	cc                   	int3
  503cc9:	cc                   	int3
  503cca:	cc                   	int3
  503ccb:	cc                   	int3
  503ccc:	cc                   	int3
  503ccd:	cc                   	int3
  503cce:	cc                   	int3
  503ccf:	cc                   	int3
  503cd0:	56                   	push   esi
  503cd1:	57                   	push   edi
  503cd2:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  503cd6:	8b f1                	mov    esi,ecx
  503cd8:	57                   	push   edi
  503cd9:	8d 8e 78 03 00 00    	lea    ecx,[esi+0x378]
  503cdf:	e8 bc 96 f5 ff       	call   0x45d3a0
  503ce4:	85 c0                	test   eax,eax
  503ce6:	74 10                	je     0x503cf8
  503ce8:	ff 8e 90 03 00 00    	dec    DWORD PTR [esi+0x390]
  503cee:	8b 07                	mov    eax,DWORD PTR [edi]
  503cf0:	8b 4f 04             	mov    ecx,DWORD PTR [edi+0x4]
  503cf3:	89 01                	mov    DWORD PTR [ecx],eax
  503cf5:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  503cf8:	5f                   	pop    edi
  503cf9:	5e                   	pop    esi
  503cfa:	c2 04 00             	ret    0x4
  503cfd:	cc                   	int3
  503cfe:	cc                   	int3
  503cff:	cc                   	int3
  503d00:	55                   	push   ebp
  503d01:	8b ec                	mov    ebp,esp
  503d03:	83 e4 f0             	and    esp,0xfffffff0
  503d06:	81 ec d4 00 00 00    	sub    esp,0xd4
  503d0c:	a0 ec 86 8f 00       	mov    al,ds:0x8f86ec
  503d11:	84 c0                	test   al,al
  503d13:	53                   	push   ebx
  503d14:	56                   	push   esi
  503d15:	8b d9                	mov    ebx,ecx
  503d17:	57                   	push   edi
  503d18:	89 5c 24 4c          	mov    DWORD PTR [esp+0x4c],ebx
  503d1c:	0f 84 a2 02 00 00    	je     0x503fc4
  503d22:	83 3b 00             	cmp    DWORD PTR [ebx],0x0
  503d25:	0f 8e 99 02 00 00    	jle    0x503fc4
  503d2b:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  503d2e:	8b 08                	mov    ecx,DWORD PTR [eax]
  503d30:	51                   	push   ecx
  503d31:	8d 94 24 a4 00 00 00 	lea    edx,[esp+0xa4]
  503d38:	52                   	push   edx
  503d39:	c7 44 24 20 00 00 00 	mov    DWORD PTR [esp+0x20],0x0
  503d40:	00 
  503d41:	e8 9a 12 f4 ff       	call   0x444fe0
  503d46:	8b 8b 78 03 00 00    	mov    ecx,DWORD PTR [ebx+0x378]
  503d4c:	8d 83 78 03 00 00    	lea    eax,[ebx+0x378]
  503d52:	83 c4 08             	add    esp,0x8
  503d55:	3b c8                	cmp    ecx,eax
  503d57:	89 4c 24 10          	mov    DWORD PTR [esp+0x10],ecx
  503d5b:	0f 84 35 02 00 00    	je     0x503f96
  503d61:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  503d65:	8b 79 08             	mov    edi,DWORD PTR [ecx+0x8]
  503d68:	8d 41 08             	lea    eax,[ecx+0x8]
  503d6b:	3b f8                	cmp    edi,eax
  503d6d:	0f 84 0f 02 00 00    	je     0x503f82
  503d73:	eb 0b                	jmp    0x503d80
  503d75:	8d a4 24 00 00 00 00 	lea    esp,[esp+0x0]
  503d7c:	8d 64 24 00          	lea    esp,[esp+0x0]
  503d80:	8b 87 80 00 00 00    	mov    eax,DWORD PTR [edi+0x80]
  503d86:	8d b7 80 00 00 00    	lea    esi,[edi+0x80]
  503d8c:	3b c6                	cmp    eax,esi
  503d8e:	0f 84 dd 01 00 00    	je     0x503f71
  503d94:	8b 47 7c             	mov    eax,DWORD PTR [edi+0x7c]
  503d97:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  503d9a:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  503d9e:	8b 81 98 00 00 00    	mov    eax,DWORD PTR [ecx+0x98]
  503da4:	6a 00                	push   0x0
  503da6:	42                   	inc    edx
  503da7:	6a 01                	push   0x1
  503da9:	50                   	push   eax
  503daa:	89 54 24 24          	mov    DWORD PTR [esp+0x24],edx
  503dae:	e8 4d f6 ff ff       	call   0x503400
  503db3:	83 c4 0c             	add    esp,0xc
  503db6:	85 c0                	test   eax,eax
  503db8:	89 83 8c 03 00 00    	mov    DWORD PTR [ebx+0x38c],eax
  503dbe:	0f 84 ad 01 00 00    	je     0x503f71
  503dc4:	8d 94 24 94 00 00 00 	lea    edx,[esp+0x94]
  503dcb:	52                   	push   edx
  503dcc:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  503dcf:	8d 44 24 68          	lea    eax,[esp+0x68]
  503dd3:	50                   	push   eax
  503dd4:	8d 4c 24 78          	lea    ecx,[esp+0x78]
  503dd8:	51                   	push   ecx
  503dd9:	52                   	push   edx
  503dda:	c7 44 24 24 00 00 00 	mov    DWORD PTR [esp+0x24],0x0
  503de1:	00 
  503de2:	e8 19 8e 1b 00       	call   0x6bcc00
  503de7:	0f b7 47 1c          	movzx  eax,WORD PTR [edi+0x1c]
  503deb:	8b 8b 8c 03 00 00    	mov    ecx,DWORD PTR [ebx+0x38c]
  503df1:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  503df4:	50                   	push   eax
  503df5:	51                   	push   ecx
  503df6:	52                   	push   edx
  503df7:	e8 e4 b0 1c 00       	call   0x6ceee0
  503dfc:	83 c4 1c             	add    esp,0x1c
  503dff:	84 c0                	test   al,al
  503e01:	0f 84 65 01 00 00    	je     0x503f6c
  503e07:	8b 36                	mov    esi,DWORD PTR [esi]
  503e09:	8d 87 80 00 00 00    	lea    eax,[edi+0x80]
  503e0f:	3b                 	cmp    esi,eax
