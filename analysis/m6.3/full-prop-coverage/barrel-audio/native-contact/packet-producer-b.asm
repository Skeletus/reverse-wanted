
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00698980 <.text+0x297980>:
  698980:	38 8b 8c 24 84 03    	cmp    BYTE PTR [ebx+0x384248c],cl
  698986:	00 00                	add    BYTE PTR [eax],al
  698988:	8b 11                	mov    edx,DWORD PTR [ecx]
  69898a:	8d 84 24 dc 01 00 00 	lea    eax,[esp+0x1dc]
  698991:	50                   	push   eax
  698992:	8d 44 24 2c          	lea    eax,[esp+0x2c]
  698996:	50                   	push   eax
  698997:	8b 84 24 88 03 00 00 	mov    eax,DWORD PTR [esp+0x388]
  69899e:	50                   	push   eax
  69899f:	ff 52 38             	call   DWORD PTR [edx+0x38]
  6989a2:	8a 84 24 90 01 00 00 	mov    al,BYTE PTR [esp+0x190]
  6989a9:	84 c0                	test   al,al
  6989ab:	74 59                	je     0x698a06
  6989ad:	8a 84 24 a4 02 00 00 	mov    al,BYTE PTR [esp+0x2a4]
  6989b4:	84 c0                	test   al,al
  6989b6:	74 4e                	je     0x698a06
  6989b8:	d9 84 24 94 01 00 00 	fld    DWORD PTR [esp+0x194]
  6989bf:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  6989c5:	df e0                	fnstsw ax
  6989c7:	f6 c4 41             	test   ah,0x41
  6989ca:	75 13                	jne    0x6989df
  6989cc:	c6 84 24 90 01 00 00 	mov    BYTE PTR [esp+0x190],0x0
  6989d3:	00 
  6989d4:	c7 84 24 94 01 00 00 	mov    DWORD PTR [esp+0x194],0x0
  6989db:	00 00 00 00 
  6989df:	d9 84 24 a8 02 00 00 	fld    DWORD PTR [esp+0x2a8]
  6989e6:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  6989ec:	df e0                	fnstsw ax
  6989ee:	f6 c4 41             	test   ah,0x41
  6989f1:	75 13                	jne    0x698a06
  6989f3:	c6 84 24 a4 02 00 00 	mov    BYTE PTR [esp+0x2a4],0x0
  6989fa:	00 
  6989fb:	c7 84 24 a8 02 00 00 	mov    DWORD PTR [esp+0x2a8],0x0
  698a02:	00 00 00 00 
  698a06:	8b 8c 24 9c 03 00 00 	mov    ecx,DWORD PTR [esp+0x39c]
  698a0d:	8b 94 24 98 03 00 00 	mov    edx,DWORD PTR [esp+0x398]
  698a14:	51                   	push   ecx
  698a15:	52                   	push   edx
  698a16:	8b 94 24 ac 02 00 00 	mov    edx,DWORD PTR [esp+0x2ac]
  698a1d:	8d 44 24 30          	lea    eax,[esp+0x30]
  698a21:	50                   	push   eax
  698a22:	8b 84 24 90 03 00 00 	mov    eax,DWORD PTR [esp+0x390]
  698a29:	8d 4c 24 40          	lea    ecx,[esp+0x40]
  698a2d:	51                   	push   ecx
  698a2e:	8b 8c 24 a0 01 00 00 	mov    ecx,DWORD PTR [esp+0x1a0]
  698a35:	52                   	push   edx
  698a36:	8b 94 24 94 03 00 00 	mov    edx,DWORD PTR [esp+0x394]
  698a3d:	50                   	push   eax
  698a3e:	51                   	push   ecx
  698a3f:	52                   	push   edx
  698a40:	e8 1b f9 ff ff       	call   0x698360
  698a45:	83 c4 20             	add    esp,0x20
  698a48:	84 c0                	test   al,al
  698a4a:	75 07                	jne    0x698a53
  698a4c:	32 c0                	xor    al,al
  698a4e:	e9 28 04 00 00       	jmp    0x698e7b
  698a53:	8b 43 10             	mov    eax,DWORD PTR [ebx+0x10]
  698a56:	89 84 24 78 01 00 00 	mov    DWORD PTR [esp+0x178],eax
  698a5d:	8b 4b 14             	mov    ecx,DWORD PTR [ebx+0x14]
  698a60:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  698a64:	89 8c 24 7c 01 00 00 	mov    DWORD PTR [esp+0x17c],ecx
  698a6b:	8b 53 18             	mov    edx,DWORD PTR [ebx+0x18]
  698a6e:	89 94 24 80 01 00 00 	mov    DWORD PTR [esp+0x180],edx
  698a75:	8b 48 10             	mov    ecx,DWORD PTR [eax+0x10]
  698a78:	89 8c 24 8c 02 00 00 	mov    DWORD PTR [esp+0x28c],ecx
  698a7f:	8b 50 14             	mov    edx,DWORD PTR [eax+0x14]
  698a82:	6a 20                	push   0x20
  698a84:	89 94 24 94 02 00 00 	mov    DWORD PTR [esp+0x294],edx
  698a8b:	8b 40 18             	mov    eax,DWORD PTR [eax+0x18]
  698a8e:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  698a92:	51                   	push   ecx
  698a93:	8d 94 24 e4 01 00 00 	lea    edx,[esp+0x1e4]
  698a9a:	52                   	push   edx
  698a9b:	8d 8c 24 d4 00 00 00 	lea    ecx,[esp+0xd4]
  698aa2:	89 84 24 a0 02 00 00 	mov    DWORD PTR [esp+0x2a0],eax
  698aa9:	e8 c2 04 df ff       	call   0x488f70
  698aae:	84 c0                	test   al,al
  698ab0:	0f 84 c1 03 00 00    	je     0x698e77
  698ab6:	8d 4c 24 48          	lea    ecx,[esp+0x48]
  698aba:	e8 11 18 ff ff       	call   0x68a2d0
  698abf:	8d 8c 24 b8 01 00 00 	lea    ecx,[esp+0x1b8]
  698ac6:	e8 85 fb de ff       	call   0x488650
  698acb:	d9 54 24 10          	fst    DWORD PTR [esp+0x10]
  698acf:	8b 84 24 90 03 00 00 	mov    eax,DWORD PTR [esp+0x390]
  698ad6:	8b 10                	mov    edx,DWORD PTR [eax]
  698ad8:	8b 4c 24 64          	mov    ecx,DWORD PTR [esp+0x64]
  698adc:	89 54 24 58          	mov    DWORD PTR [esp+0x58],edx
  698ae0:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  698ae3:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  698ae6:	89 54 24 5c          	mov    DWORD PTR [esp+0x5c],edx
  698aea:	89 44 24 60          	mov    DWORD PTR [esp+0x60],eax
  698aee:	8b d5                	mov    edx,ebp
  698af0:	8b 02                	mov    eax,DWORD PTR [edx]
  698af2:	89 44 24 48          	mov    DWORD PTR [esp+0x48],eax
  698af6:	8b 42 04             	mov    eax,DWORD PTR [edx+0x4]
  698af9:	8b 52 08             	mov    edx,DWORD PTR [edx+0x8]
  698afc:	83 e1 f9             	and    ecx,0xfffffff9
  698aff:	89 44 24 4c          	mov    DWORD PTR [esp+0x4c],eax
  698b03:	89 54 24 50          	mov    DWORD PTR [esp+0x50],edx
  698b07:	8b 94 24 d0 01 00 00 	mov    edx,DWORD PTR [esp+0x1d0]
  698b0e:	b8 02 00 00 00       	mov    eax,0x2
  698b13:	83 c9 01             	or     ecx,0x1
  698b16:	3b d0                	cmp    edx,eax
  698b18:	74 0d                	je     0x698b27
  698b1a:	39 84 24 e4 02 00 00 	cmp    DWORD PTR [esp+0x2e4],eax
  698b21:	74 04                	je     0x698b27
  698b23:	33 c0                	xor    eax,eax
  698b25:	eb 05                	jmp    0x698b2c
  698b27:	b8 01 00 00 00       	mov    eax,0x1
  698b2c:	8b 94 24 b0 01 00 00 	mov    edx,DWORD PTR [esp+0x1b0]
  698b33:	d9 5c 24 74          	fstp   DWORD PTR [esp+0x74]
  698b37:	c1 e0 07             	shl    eax,0x7
  698b3a:	33 c1                	xor    eax,ecx
  698b3c:	25 80 00 00 00       	and    eax,0x80
  698b41:	33 c8                	xor    ecx,eax
  698b43:	8b 84 24 ac 01 00 00 	mov    eax,DWORD PTR [esp+0x1ac]
  698b4a:	89 84 24 b8 00 00 00 	mov    DWORD PTR [esp+0xb8],eax
  698b51:	8b 84 24 b4 01 00 00 	mov    eax,DWORD PTR [esp+0x1b4]
  698b58:	89 84 24 c0 00 00 00 	mov    DWORD PTR [esp+0xc0],eax
  698b5f:	8b 84 24 a4 01 00 00 	mov    eax,DWORD PTR [esp+0x1a4]
  698b66:	89 94 24 bc 00 00 00 	mov    DWORD PTR [esp+0xbc],edx
  698b6d:	8b 94 24 a0 01 00 00 	mov    edx,DWORD PTR [esp+0x1a0]
  698b74:	89 44 24 6c          	mov    DWORD PTR [esp+0x6c],eax
  698b78:	89 54 24 68          	mov    DWORD PTR [esp+0x68],edx
  698b7c:	8b 94 24 a8 01 00 00 	mov    edx,DWORD PTR [esp+0x1a8]
  698b83:	89 54 24 70          	mov    DWORD PTR [esp+0x70],edx
  698b87:	8d 43 20             	lea    eax,[ebx+0x20]
  698b8a:	8b 10                	mov    edx,DWORD PTR [eax]
  698b8c:	89 94 24 98 00 00 00 	mov    DWORD PTR [esp+0x98],edx
  698b93:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  698b96:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  698b99:	89 84 24 a0 00 00 00 	mov    DWORD PTR [esp+0xa0],eax
  698ba0:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  698ba4:	83 c0 20             	add    eax,0x20
  698ba7:	89 94 24 9c 00 00 00 	mov    DWORD PTR [esp+0x9c],edx
  698bae:	8b 10                	mov    edx,DWORD PTR [eax]
  698bb0:	89 94 24 a8 00 00 00 	mov    DWORD PTR [esp+0xa8],edx
  698bb7:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  698bba:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  698bbd:	89 84 24 b0 00 00 00 	mov    DWORD PTR [esp+0xb0],eax
  698bc4:	8a 84 24 90 01 00 00 	mov    al,BYTE PTR [esp+0x190]
  698bcb:	84 c0                	test   al,al
  698bcd:	89 4c 24 64          	mov    DWORD PTR [esp+0x64],ecx
  698bd1:	89 94 24 ac 00 00 00 	mov    DWORD PTR [esp+0xac],edx
  698bd8:	75 4f                	jne    0x698c29
  698bda:	8b 94 24 6c 01 00 00 	mov    edx,DWORD PTR [esp+0x16c]
  698be1:	8d 4b 30             	lea    ecx,[ebx+0x30]
  698be4:	89 11                	mov    DWORD PTR [ecx],edx
  698be6:	8b 84 24 70 01 00 00 	mov    eax,DWORD PTR [esp+0x170]
  698bed:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  698bf0:	8b 94 24 74 01 00 00 	mov    edx,DWORD PTR [esp+0x174]
  698bf7:	89 51 08             	mov    DWORD PTR [ecx+0x8],edx
  698bfa:	8b 84 24 60 01 00 00 	mov    eax,DWORD PTR [esp+0x160]
  698c01:	89 43 20             	mov    DWORD PTR [ebx+0x20],eax
  698c04:	8b 8c 24 64 01 00 00 	mov    ecx,DWORD PTR [esp+0x164]
  698c0b:	89 4b 24             	mov    DWORD PTR [ebx+0x24],ecx
  698c0e:	8b 94 24 68 01 00 00 	mov    edx,DWORD PTR [esp+0x168]
  698c15:	80 4b 1c 40          	or     BYTE PTR [ebx+0x1c],0x40
  698c19:	89 53 28             	mov    DWORD PTR [ebx+0x28],edx
  698c1c:	c6 43 5d 00          	mov    BYTE PTR [ebx+0x5d],0x0
  698c20:	8d 8c 24 c8 00 00 00 	lea    ecx,[esp+0xc8]
  698c27:	eb 0e                	jmp    0x698c37
  698c29:	83 c9 08             	or     ecx,0x8
  698c2c:	89 4c 24 64          	mov    DWORD PTR [esp+0x64],ecx
  698c30:	8d 8c 24 dc 01 00 00 	lea    ecx,[esp+0x1dc]
  698c37:	e8 04 19 ff ff       	call   0x68a540
  698c3c:	d8 4c 24 10          	fmul   DWORD PTR [esp+0x10]
  698c40:	8a 84 24 a4 02 00 00 	mov    al,BYTE PTR [esp+0x2a4]
  698c47:	84 c0                	test   al,al
  698c49:	d9 9c 24 a4 00 00 00 	fstp   DWORD PTR [esp+0xa4]
  698c50:	75 53                	jne    0x698ca5
  698c52:	8b 94 24 80 02 00 00 	mov    edx,DWORD PTR [esp+0x280]
  698c59:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  698c5d:	8d 48 30             	lea    ecx,[eax+0x30]
  698c60:	89 11                	mov    DWORD PTR [ecx],edx
  698c62:	8b 94 24 84 02 00 00 	mov    edx,DWORD PTR [esp+0x284]
  698c69:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  698c6c:	8b 94 24 88 02 00 00 	mov    edx,DWORD PTR [esp+0x288]
  698c73:	89 51 08             	mov    DWORD PTR [ecx+0x8],edx
  698c76:	8b 8c 24 74 02 00 00 	mov    ecx,DWORD PTR [esp+0x274]
  698c7d:	89 48 20             	mov    DWORD PTR [eax+0x20],ecx
  698c80:	8b 94 24 78 02 00 00 	mov    edx,DWORD PTR [esp+0x278]
  698c87:	89 50 24             	mov    DWORD PTR [eax+0x24],edx
  698c8a:	8b 8c 24 7c 02 00 00 	mov    ecx,DWORD PTR [esp+0x27c]
  698c91:	80 48 1c 40          	or     BYTE PTR [eax+0x1c],0x40
  698c95:	89 48 28             	mov    DWORD PTR [eax+0x28],ecx
  698c98:	c6 40 5d 00          	mov    BYTE PTR [eax+0x5d],0x0
  698c9c:	8d 8c 24 dc 01 00 00 	lea    ecx,[esp+0x1dc]
  698ca3:	eb 0c                	jmp    0x698cb1
  698ca5:	83 4c 24 64 20       	or     DWORD PTR [esp+0x64],0x20
  698caa:	8d 8c 24 c8 00 00 00 	lea    ecx,[esp+0xc8]
  698cb1:	e8 8a 18 ff ff       	call   0x68a540
  698cb6:	d8 4c 24 10          	fmul   DWORD PTR [esp+0x10]
  698cba:	8d 94 24 f0 02 00 00 	lea    edx,[esp+0x2f0]
  698cc1:	52                   	push   edx
  698cc2:	56                   	push   esi
  698cc3:	d9 9c 24 bc 00 00 00 	fstp   DWORD PTR [esp+0xbc]
  698cca:	e8 e1 d8 dc ff       	call   0x4665b0
  698ccf:	8d 84 24 38 03 00 00 	lea    eax,[esp+0x338]
  698cd6:	50                   	push   eax
  698cd7:	57                   	push   edi
  698cd8:	e8 d3 d8 dc ff       	call   0x4665b0
  698cdd:	8b 8c 24 90 03 00 00 	mov    ecx,DWORD PTR [esp+0x390]
  698ce4:	8b 51 48             	mov    edx,DWORD PTR [ecx+0x48]
  698ce7:	83 c1 48             	add    ecx,0x48
  698cea:	83 c4 10             	add    esp,0x10
  698ced:	ff 52 04             	call   DWORD PTR [edx+0x4]
  698cf0:	d9 45 00             	fld    DWORD PTR [ebp+0x0]
  698cf3:	d8 63 10             	fsub   DWORD PTR [ebx+0x10]
  698cf6:	8b 8c 24 88 03 00 00 	mov    ecx,DWORD PTR [esp+0x388]
  698cfd:	8b 51 48             	mov    edx,DWORD PTR [ecx+0x48]
  698d00:	83 c0 08             	add    eax,0x8
  698d03:	8b 00                	mov    eax,DWORD PTR [eax]
  698d05:	d9 5c 24 78          	fstp   DWORD PTR [esp+0x78]
  698d09:	d9 45 04             	fld    DWORD PTR [ebp+0x4]
  698d0c:	89 84 24 84 00 00 00 	mov    DWORD PTR [esp+0x84],eax
  698d13:	d8 63 14             	fsub   DWORD PTR [ebx+0x14]
  698d16:	8d 44 24 78          	lea    eax,[esp+0x78]
  698d1a:	50                   	push   eax
  698d1b:	8d 8c 24 f4 02 00 00 	lea    ecx,[esp+0x2f4]
  698d22:	d9 9c 24 80 00 00 00 	fstp   DWORD PTR [esp+0x80]
  698d29:	89 54 24 58          	mov    DWORD PTR [esp+0x58],edx
  698d2d:	d9 45 08             	fld    DWORD PTR [ebp+0x8]
  698d30:	51                   	push   ecx
  698d31:	d8 63 18             	fsub   DWORD PTR [ebx+0x18]
  698d34:	8b d0                	mov    edx,eax
  698d36:	52                   	push   edx
  698d37:	d9 9c 24 8c 00 00 00 	fstp   DWORD PTR [esp+0x8c]
  698d3e:	e8 2d 89 d6 ff       	call   0x401670
  698d43:	8b 8c 24 90 03 00 00 	mov    ecx,DWORD PTR [esp+0x390]
  698d4a:	8b 41 48             	mov    eax,DWORD PTR [ecx+0x48]
  698d4d:	83 c1 48             	add    ecx,0x48
  698d50:	83 c4 0c             	add    esp,0xc
  698d53:	ff 50 04             	call   DWORD PTR [eax+0x4]
  698d56:	d9 45 00             	fld    DWORD PTR [ebp+0x0]
  698d59:	8b 74 24 24          	mov    esi,DWORD PTR [esp+0x24]
  698d5d:	d8 66 10             	fsub   DWORD PTR [esi+0x10]
  698d60:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  698d63:	8b 94 24 8c 03 00 00 	mov    edx,DWORD PTR [esp+0x38c]
  698d6a:	83 c0 08             	add    eax,0x8
  698d6d:	8b 42 48             	mov    eax,DWORD PTR [edx+0x48]
  698d70:	d9 9c 24 88 00 00 00 	fstp   DWORD PTR [esp+0x88]
  698d77:	d9 45 04             	fld    DWORD PTR [ebp+0x4]
  698d7a:	89 8c 24 94 00 00 00 	mov    DWORD PTR [esp+0x94],ecx
  698d81:	d8 66 14             	fsub   DWORD PTR [esi+0x14]
  698d84:	8d 8c 24 88 00 00 00 	lea    ecx,[esp+0x88]
  698d8b:	51                   	push   ecx
  698d8c:	8d 94 24 34 03 00 00 	lea    edx,[esp+0x334]
  698d93:	d9 9c 24 90 00 00 00 	fstp   DWORD PTR [esp+0x90]
  698d9a:	89 84 24 c8 00 00 00 	mov    DWORD PTR [esp+0xc8],eax
  698da1:	d9 45 08             	fld    DWORD PTR [ebp+0x8]
  698da4:	52                   	push   edx
  698da5:	d8 66 18             	fsub   DWORD PTR [esi+0x18]
  698da8:	8b c1                	mov    eax,ecx
  698daa:	50                   	push   eax
  698dab:	d9 9c 24 9c 00 00 00 	fstp   DWORD PTR [esp+0x9c]
  698db2:	e8 b9 88 d6 ff       	call   0x401670
  698db7:	8b 4c 24 70          	mov    ecx,DWORD PTR [esp+0x70]
  698dbb:	83 c4 0c             	add    esp,0xc
  698dbe:	f6 c1 08             	test   cl,0x8
  698dc1:	75 11                	jne    0x698dd4
  698dc3:	8a 53 1c             	mov    dl,BYTE PTR [ebx+0x1c]
  698dc6:	d0 ea                	shr    dl,1
  698dc8:	f6 c2 01             	test   dl,0x1
  698dcb:	74 07                	je     0x698dd4
  698dcd:	b8 01 00 00 00       	mov    eax,0x1
  698dd2:	eb 02                	jmp    0x698dd6
  698dd4:	33 c0                	xor    eax,eax
  698dd6:	c1 e0 04             	shl    eax,0x4
  698dd9:	33 c1                	xor    eax,ecx
  698ddb:	83 e0 10             	and    eax,0x10
  698dde:	33 c8                	xor    ecx,eax
  698de0:	f6 c1 20             	test   cl,0x20
  698de3:	75 10                	jne    0x698df5
  698de5:	8a 46 1c             	mov    al,BYTE PTR [esi+0x1c]
  698de8:	d0 e8                	shr    al,1
  698dea:	a8 01                	test   al,0x1
  698dec:	74 07                	je     0x698df5
  698dee:	b8 01 00 00 00       	mov    eax,0x1
  698df3:	eb 02                	jmp    0x698df7
  698df5:	33 c0                	xor    eax,eax
  698df7:	c1 e0 06             	shl    eax,0x6
  698dfa:	33 c1                	xor    eax,ecx
  698dfc:	83 e0 40             	and    eax,0x40
  698dff:	33 c8                	xor    ecx,eax
  698e01:	68 88 00 00 00       	push   0x88
  698e06:	89 4c 24 68          	mov    DWORD PTR [esp+0x68],ecx
  698e0a:	e8 f1 e5 f8 ff       	call   0x627400
  698e0f:	83 c4 04             	add    esp,0x4
  698e12:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  698e16:	85 c0                	test   eax,eax
  698e18:	c7 84 24 78 03 00 00 	mov    DWORD PTR [esp+0x378],0x0
  698e1f:	00 00 00 00 
  698e23:	74 1d                	je     0x698e42
  698e25:	81 ec 80 00 00 00    	sub    esp,0x80
  698e2b:	8b fc                	mov    edi,esp
  698e2d:	b9 20 00 00 00       	mov    ecx,0x20
  698e32:	8d b4 24 c8 00 00 00 	lea    esi,[esp+0xc8]
  698e39:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  698e3b:	8b c8                	mov    ecx,eax
  698e3d:	e8 8e 83 f8 ff       	call   0x6211d0
  698e42:	8a 5c 24 64          	mov    bl,BYTE PTR [esp+0x64]
  698e46:	f6 c3 10             	test   bl,0x10
  698e49:	c7 84 24 78 03 00 00 	mov    DWORD PTR [esp+0x378],0xffffffff
  698e50:	ff ff ff ff 
  698e54:	74 0c                	je     0x698e62
  698e56:	8b 8c 24 80 03 00 00 	mov    ecx,DWORD PTR [esp+0x380]
  698e5d:	e8 ee e1 ff ff       	call   0x697050
  698e62:	f6 c3 40             	test   bl,0x40
  698e65:	74 0c                	je     0x698e73
  698e67:	8b 8c 24 84 03 00 00 	mov    ecx,DWORD PTR [esp+0x384]
  698e6e:	e8 dd e1 ff ff       	call   0x697050
  698e73:	b0 01                	mov    al,0x1
  698e75:	eb 04                	jmp    0x698e7b
  698e77:	8a 44 24 17          	mov    al,BYTE PTR [esp+0x17]
  698e7b:	8b                   	.byte 0x8b
  698e7c:	8c 24 70             	mov    WORD PTR [eax+esi*2],fs
  698e7f:	03                   	.byte 0x3
