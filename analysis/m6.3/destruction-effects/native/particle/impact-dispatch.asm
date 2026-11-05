
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00768a80 <.text+0x367a80>:
  768a80:	49                   	dec    ecx
  768a81:	d8 1d 58 10 89 00    	fcomp  DWORD PTR ds:0x891058
  768a87:	df e0                	fnstsw ax
  768a89:	f6 c4 41             	test   ah,0x41
  768a8c:	75 07                	jne    0x768a95
  768a8e:	e8 bd fb ff ff       	call   0x768650
  768a93:	eb 35                	jmp    0x768aca
  768a95:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  768a99:	d8 1d e8 10 89 00    	fcomp  DWORD PTR ds:0x8910e8
  768a9f:	df e0                	fnstsw ax
  768aa1:	f6 c4 05             	test   ah,0x5
  768aa4:	7a 07                	jp     0x768aad
  768aa6:	e8 e5 fb ff ff       	call   0x768690
  768aab:	eb 1d                	jmp    0x768aca
  768aad:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  768ab1:	d8 1d 58 10 89 00    	fcomp  DWORD PTR ds:0x891058
  768ab7:	df e0                	fnstsw ax
  768ab9:	f6 c4 41             	test   ah,0x41
  768abc:	75 07                	jne    0x768ac5
  768abe:	e8 3d fb ff ff       	call   0x768600
  768ac3:	eb 05                	jmp    0x768aca
  768ac5:	e8 a6 fb ff ff       	call   0x768670
  768aca:	8d 4c 24 08          	lea    ecx,[esp+0x8]
  768ace:	50                   	push   eax
  768acf:	e8 dc 33 cf ff       	call   0x45beb0
  768ad4:	39 74 24 0c          	cmp    DWORD PTR [esp+0xc],esi
  768ad8:	74 3c                	je     0x768b16
  768ada:	39 74 24 08          	cmp    DWORD PTR [esp+0x8],esi
  768ade:	74 36                	je     0x768b16
  768ae0:	8d 44 24 08          	lea    eax,[esp+0x8]
  768ae4:	50                   	push   eax
  768ae5:	8b cb                	mov    ecx,ebx
  768ae7:	e8 64 9e ce ff       	call   0x452950
  768aec:	39 74 24 10          	cmp    DWORD PTR [esp+0x10],esi
  768af0:	c7 44 24 1c ff ff ff 	mov    DWORD PTR [esp+0x1c],0xffffffff
  768af7:	ff 
  768af8:	74 3e                	je     0x768b38
  768afa:	8d 4c 24 08          	lea    ecx,[esp+0x8]
  768afe:	e8 9d 1d cf ff       	call   0x45a8a0
  768b03:	5e                   	pop    esi
  768b04:	8b c3                	mov    eax,ebx
  768b06:	5b                   	pop    ebx
  768b07:	8b 4c 24 0c          	mov    ecx,DWORD PTR [esp+0xc]
  768b0b:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  768b12:	83 c4 18             	add    esp,0x18
  768b15:	c3                   	ret
  768b16:	39 74 24 10          	cmp    DWORD PTR [esp+0x10],esi
  768b1a:	c7 44 24 1c ff ff ff 	mov    DWORD PTR [esp+0x1c],0xffffffff
  768b21:	ff 
  768b22:	74 09                	je     0x768b2d
  768b24:	8d 4c 24 08          	lea    ecx,[esp+0x8]
  768b28:	e8 73 1d cf ff       	call   0x45a8a0
  768b2d:	8b 4f 08             	mov    ecx,DWORD PTR [edi+0x8]
  768b30:	51                   	push   ecx
  768b31:	8b cb                	mov    ecx,ebx
  768b33:	e8 18 9e ce ff       	call   0x452950
  768b38:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  768b3c:	5e                   	pop    esi
  768b3d:	8b c3                	mov    eax,ebx
  768b3f:	5b                   	pop    ebx
  768b40:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  768b47:	83 c4 18             	add    esp,0x18
  768b4a:	c3                   	ret
  768b4b:	cc                   	int3
  768b4c:	cc                   	int3
  768b4d:	cc                   	int3
  768b4e:	cc                   	int3
  768b4f:	cc                   	int3
  768b50:	c7 41 3c 00 00 00 00 	mov    DWORD PTR [ecx+0x3c],0x0
  768b57:	c3                   	ret
  768b58:	cc                   	int3
  768b59:	cc                   	int3
  768b5a:	cc                   	int3
  768b5b:	cc                   	int3
  768b5c:	cc                   	int3
  768b5d:	cc                   	int3
  768b5e:	cc                   	int3
  768b5f:	cc                   	int3
  768b60:	56                   	push   esi
  768b61:	8b f1                	mov    esi,ecx
  768b63:	e8 38 9e c9 ff       	call   0x4029a0
  768b68:	8b c6                	mov    eax,esi
  768b6a:	5e                   	pop    esi
  768b6b:	c3                   	ret
  768b6c:	cc                   	int3
  768b6d:	cc                   	int3
  768b6e:	cc                   	int3
  768b6f:	cc                   	int3
  768b70:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  768b74:	c7 40 3c 00 00 00 00 	mov    DWORD PTR [eax+0x3c],0x0
  768b7b:	c3                   	ret
  768b7c:	cc                   	int3
  768b7d:	cc                   	int3
  768b7e:	cc                   	int3
  768b7f:	cc                   	int3
  768b80:	8b c1                	mov    eax,ecx
  768b82:	33 c9                	xor    ecx,ecx
  768b84:	89 48 34             	mov    DWORD PTR [eax+0x34],ecx
  768b87:	89 48 38             	mov    DWORD PTR [eax+0x38],ecx
  768b8a:	89 48 3c             	mov    DWORD PTR [eax+0x3c],ecx
  768b8d:	c3                   	ret
  768b8e:	cc                   	int3
  768b8f:	cc                   	int3
  768b90:	8b 0d 88 38 9b 00    	mov    ecx,DWORD PTR ds:0x9b3888
  768b96:	85 c9                	test   ecx,ecx
  768b98:	74 06                	je     0x768ba0
  768b9a:	8b 01                	mov    eax,DWORD PTR [ecx]
  768b9c:	6a 01                	push   0x1
  768b9e:	ff 10                	call   DWORD PTR [eax]
  768ba0:	c7 05 88 38 9b 00 00 	mov    DWORD PTR ds:0x9b3888,0x0
  768ba7:	00 00 00 
  768baa:	c3                   	ret
  768bab:	cc                   	int3
  768bac:	cc                   	int3
  768bad:	cc                   	int3
  768bae:	cc                   	int3
  768baf:	cc                   	int3
  768bb0:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  768bb4:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  768bb8:	c1 e1 04             	shl    ecx,0x4
  768bbb:	81 c1 60 39 9b 00    	add    ecx,0x9b3960
  768bc1:	8b 11                	mov    edx,DWORD PTR [ecx]
  768bc3:	89 10                	mov    DWORD PTR [eax],edx
  768bc5:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  768bc8:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  768bcb:	8b 51 08             	mov    edx,DWORD PTR [ecx+0x8]
  768bce:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  768bd1:	8b 49 0c             	mov    ecx,DWORD PTR [ecx+0xc]
  768bd4:	89 48 0c             	mov    DWORD PTR [eax+0xc],ecx
  768bd7:	c3                   	ret
  768bd8:	cc                   	int3
  768bd9:	cc                   	int3
  768bda:	cc                   	int3
  768bdb:	cc                   	int3
  768bdc:	cc                   	int3
  768bdd:	cc                   	int3
  768bde:	cc                   	int3
  768bdf:	cc                   	int3
  768be0:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  768be4:	8b 0c 85 0c 5d 90 00 	mov    ecx,DWORD PTR [eax*4+0x905d0c]
  768beb:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  768bef:	89 08                	mov    DWORD PTR [eax],ecx
  768bf1:	c3                   	ret
  768bf2:	cc                   	int3
  768bf3:	cc                   	int3
  768bf4:	cc                   	int3
  768bf5:	cc                   	int3
  768bf6:	cc                   	int3
  768bf7:	cc                   	int3
  768bf8:	cc                   	int3
  768bf9:	cc                   	int3
  768bfa:	cc                   	int3
  768bfb:	cc                   	int3
  768bfc:	cc                   	int3
  768bfd:	cc                   	int3
  768bfe:	cc                   	int3
  768bff:	cc                   	int3
  768c00:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  768c04:	8b 0c 85 28 5d 90 00 	mov    ecx,DWORD PTR [eax*4+0x905d28]
  768c0b:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  768c0f:	89 08                	mov    DWORD PTR [eax],ecx
  768c11:	c3                   	ret
  768c12:	cc                   	int3
  768c13:	cc                   	int3
  768c14:	cc                   	int3
  768c15:	cc                   	int3
  768c16:	cc                   	int3
  768c17:	cc                   	int3
  768c18:	cc                   	int3
  768c19:	cc                   	int3
  768c1a:	cc                   	int3
  768c1b:	cc                   	int3
  768c1c:	cc                   	int3
  768c1d:	cc                   	int3
  768c1e:	cc                   	int3
  768c1f:	cc                   	int3
  768c20:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  768c24:	83 f8 01             	cmp    eax,0x1
  768c27:	75 06                	jne    0x768c2f
  768c29:	b8 b0 5b 8b 00       	mov    eax,0x8b5bb0
  768c2e:	c3                   	ret
  768c2f:	85 c0                	test   eax,eax
  768c31:	b8 a8 5b 8b 00       	mov    eax,0x8b5ba8
  768c36:	74 05                	je     0x768c3d
  768c38:	b8 8c 5b 8b 00       	mov    eax,0x8b5b8c
  768c3d:	c3                   	ret
  768c3e:	cc                   	int3
  768c3f:	cc                   	int3
  768c40:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  768c44:	83 f8 01             	cmp    eax,0x1
  768c47:	75 06                	jne    0x768c4f
  768c49:	b8 dc 5b 8b 00       	mov    eax,0x8b5bdc
  768c4e:	c3                   	ret
  768c4f:	85 c0                	test   eax,eax
  768c51:	b8 78 09 89 00       	mov    eax,0x890978
  768c56:	74 05                	je     0x768c5d
  768c58:	b8 b8 5b 8b 00       	mov    eax,0x8b5bb8
  768c5d:	c3                   	ret
  768c5e:	cc                   	int3
  768c5f:	cc                   	int3
  768c60:	56                   	push   esi
  768c61:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  768c65:	68 ec 5b 8b 00       	push   0x8b5bec
  768c6a:	56                   	push   esi
  768c6b:	e8 60 81 cf ff       	call   0x460dd0
  768c70:	83 c4 08             	add    esp,0x8
  768c73:	85 c0                	test   eax,eax
  768c75:	74 16                	je     0x768c8d
  768c77:	68 e4 5b 8b 00       	push   0x8b5be4
  768c7c:	56                   	push   esi
  768c7d:	e8 4e 81 cf ff       	call   0x460dd0
  768c82:	83 c4 08             	add    esp,0x8
  768c85:	85 c0                	test   eax,eax
  768c87:	74 04                	je     0x768c8d
  768c89:	32 c0                	xor    al,al
  768c8b:	5e                   	pop    esi
  768c8c:	c3                   	ret
  768c8d:	b0 01                	mov    al,0x1
  768c8f:	5e                   	pop    esi
  768c90:	c3                   	ret
  768c91:	cc                   	int3
  768c92:	cc                   	int3
  768c93:	cc                   	int3
  768c94:	cc                   	int3
  768c95:	cc                   	int3
  768c96:	cc                   	int3
  768c97:	cc                   	int3
  768c98:	cc                   	int3
  768c99:	cc                   	int3
  768c9a:	cc                   	int3
  768c9b:	cc                   	int3
  768c9c:	cc                   	int3
  768c9d:	cc                   	int3
  768c9e:	cc                   	int3
  768c9f:	cc                   	int3
  768ca0:	a1 20 39 9b 00       	mov    eax,ds:0x9b3920
  768ca5:	c3                   	ret
  768ca6:	cc                   	int3
  768ca7:	cc                   	int3
  768ca8:	cc                   	int3
  768ca9:	cc                   	int3
  768caa:	cc                   	int3
  768cab:	cc                   	int3
  768cac:	cc                   	int3
  768cad:	cc                   	int3
  768cae:	cc                   	int3
  768caf:	cc                   	int3
  768cb0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  768cb4:	a3 20 39 9b 00       	mov    ds:0x9b3920,eax
  768cb9:	c3                   	ret
  768cba:	cc                   	int3
  768cbb:	cc                   	int3
  768cbc:	cc                   	int3
  768cbd:	cc                   	int3
  768cbe:	cc                   	int3
  768cbf:	cc                   	int3
  768cc0:	c3                   	ret
  768cc1:	cc                   	int3
  768cc2:	cc                   	int3
  768cc3:	cc                   	int3
  768cc4:	cc                   	int3
  768cc5:	cc                   	int3
  768cc6:	cc                   	int3
  768cc7:	cc                   	int3
  768cc8:	cc                   	int3
  768cc9:	cc                   	int3
  768cca:	cc                   	int3
  768ccb:	cc                   	int3
  768ccc:	cc                   	int3
  768ccd:	cc                   	int3
  768cce:	cc                   	int3
  768ccf:	cc                   	int3
