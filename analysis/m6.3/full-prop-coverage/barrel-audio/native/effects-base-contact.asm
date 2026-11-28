
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0069baf0 <.text+0x29aaf0>:
  69baf0:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  69baf6:	6a ff                	push   0xffffffff
  69baf8:	68 b0 c3 87 00       	push   0x87c3b0
  69bafd:	50                   	push   eax
  69bafe:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  69bb05:	83 ec 48             	sub    esp,0x48
  69bb08:	55                   	push   ebp
  69bb09:	8b e9                	mov    ebp,ecx
  69bb0b:	8a 45 e5             	mov    al,BYTE PTR [ebp-0x1b]
  69bb0e:	84 c0                	test   al,al
  69bb10:	0f 85 06 02 00 00    	jne    0x69bd1c
  69bb16:	53                   	push   ebx
  69bb17:	56                   	push   esi
  69bb18:	8b 74 24 64          	mov    esi,DWORD PTR [esp+0x64]
  69bb1c:	8b 46 1c             	mov    eax,DWORD PTR [esi+0x1c]
  69bb1f:	24 07                	and    al,0x7
  69bb21:	3c 02                	cmp    al,0x2
  69bb23:	57                   	push   edi
  69bb24:	75 7b                	jne    0x69bba1
  69bb26:	8b 4e 7c             	mov    ecx,DWORD PTR [esi+0x7c]
  69bb29:	51                   	push   ecx
  69bb2a:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  69bb2e:	e8 2d db 04 00       	call   0x6e9660
  69bb33:	8b 4e 5c             	mov    ecx,DWORD PTR [esi+0x5c]
  69bb36:	8b 55 b8             	mov    edx,DWORD PTR [ebp-0x48]
  69bb39:	8d 5e 10             	lea    ebx,[esi+0x10]
  69bb3c:	53                   	push   ebx
  69bb3d:	8d 46 20             	lea    eax,[esi+0x20]
  69bb40:	50                   	push   eax
  69bb41:	56                   	push   esi
  69bb42:	51                   	push   ecx
  69bb43:	8d 7d b8             	lea    edi,[ebp-0x48]
  69bb46:	8d 44 24 2c          	lea    eax,[esp+0x2c]
  69bb4a:	50                   	push   eax
  69bb4b:	8b cf                	mov    ecx,edi
  69bb4d:	c7 44 24 74 00 00 00 	mov    DWORD PTR [esp+0x74],0x0
  69bb54:	00 
  69bb55:	ff 52 28             	call   DWORD PTR [edx+0x28]
  69bb58:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  69bb5c:	c7 44 24 60 ff ff ff 	mov    DWORD PTR [esp+0x60],0xffffffff
  69bb63:	ff 
  69bb64:	e8 c7 e8 db ff       	call   0x45a430
  69bb69:	8b 4e 7c             	mov    ecx,DWORD PTR [esi+0x7c]
  69bb6c:	51                   	push   ecx
  69bb6d:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  69bb71:	e8 ea da 04 00       	call   0x6e9660
  69bb76:	8b 17                	mov    edx,DWORD PTR [edi]
  69bb78:	53                   	push   ebx
  69bb79:	8d 46 70             	lea    eax,[esi+0x70]
  69bb7c:	50                   	push   eax
  69bb7d:	56                   	push   esi
  69bb7e:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  69bb82:	51                   	push   ecx
  69bb83:	8b cf                	mov    ecx,edi
  69bb85:	c7 44 24 70 01 00 00 	mov    DWORD PTR [esp+0x70],0x1
  69bb8c:	00 
  69bb8d:	ff 52 2c             	call   DWORD PTR [edx+0x2c]
  69bb90:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  69bb94:	c7 44 24 60 ff ff ff 	mov    DWORD PTR [esp+0x60],0xffffffff
  69bb9b:	ff 
  69bb9c:	e8 8f e8 db ff       	call   0x45a430
  69bba1:	8b 56 1c             	mov    edx,DWORD PTR [esi+0x1c]
  69bba4:	80 e2 07             	and    dl,0x7
  69bba7:	80 fa 01             	cmp    dl,0x1
  69bbaa:	0f 85 e8 00 00 00    	jne    0x69bc98
  69bbb0:	8d 46 10             	lea    eax,[esi+0x10]
  69bbb3:	8b 08                	mov    ecx,DWORD PTR [eax]
  69bbb5:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  69bbb8:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  69bbbb:	89 4c 24 10          	mov    DWORD PTR [esp+0x10],ecx
  69bbbf:	8b 4e 7c             	mov    ecx,DWORD PTR [esi+0x7c]
  69bbc2:	51                   	push   ecx
  69bbc3:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  69bbc7:	89 54 24 18          	mov    DWORD PTR [esp+0x18],edx
  69bbcb:	89 44 24 1c          	mov    DWORD PTR [esp+0x1c],eax
  69bbcf:	e8 8c da 04 00       	call   0x6e9660
  69bbd4:	8b 45 ec             	mov    eax,DWORD PTR [ebp-0x14]
  69bbd7:	8b 7e 4c             	mov    edi,DWORD PTR [esi+0x4c]
  69bbda:	3b 78 08             	cmp    edi,DWORD PTR [eax+0x8]
  69bbdd:	8b 56 5c             	mov    edx,DWORD PTR [esi+0x5c]
  69bbe0:	c7 44 24 60 02 00 00 	mov    DWORD PTR [esp+0x60],0x2
  69bbe7:	00 
  69bbe8:	89 54 24 68          	mov    DWORD PTR [esp+0x68],edx
  69bbec:	75 62                	jne    0x69bc50
  69bbee:	d9 44 24 10          	fld    DWORD PTR [esp+0x10]
  69bbf2:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  69bbf5:	d8 0d 20 ac 8a 00    	fmul   DWORD PTR ds:0x8aac20
  69bbfb:	50                   	push   eax
  69bbfc:	8d 4c 24 34          	lea    ecx,[esp+0x34]
  69bc00:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  69bc04:	d9 44 24 18          	fld    DWORD PTR [esp+0x18]
  69bc08:	d8 0d 20 ac 8a 00    	fmul   DWORD PTR ds:0x8aac20
  69bc0e:	d9 5c 24 18          	fstp   DWORD PTR [esp+0x18]
  69bc12:	d9 44 24 1c          	fld    DWORD PTR [esp+0x1c]
  69bc16:	d8 0d 20 ac 8a 00    	fmul   DWORD PTR ds:0x8aac20
  69bc1c:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  69bc20:	e8 3b da 04 00       	call   0x6e9660
  69bc25:	8b 4c 24 34          	mov    ecx,DWORD PTR [esp+0x34]
  69bc29:	51                   	push   ecx
  69bc2a:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  69bc2e:	c6 44 24 64 03       	mov    BYTE PTR [esp+0x64],0x3
  69bc33:	e8 28 eb db ff       	call   0x45a760
  69bc38:	8d 4c 24 30          	lea    ecx,[esp+0x30]
  69bc3c:	c6 44 24 60 02       	mov    BYTE PTR [esp+0x60],0x2
  69bc41:	e8 ea e7 db ff       	call   0x45a430
  69bc46:	8b 56 6c             	mov    edx,DWORD PTR [esi+0x6c]
  69bc49:	8b 7e 3c             	mov    edi,DWORD PTR [esi+0x3c]
  69bc4c:	89 54 24 68          	mov    DWORD PTR [esp+0x68],edx
  69bc50:	8b 45 b8             	mov    eax,DWORD PTR [ebp-0x48]
  69bc53:	57                   	push   edi
  69bc54:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  69bc58:	51                   	push   ecx
  69bc59:	8b 4c 24 70          	mov    ecx,DWORD PTR [esp+0x70]
  69bc5d:	8d 56 20             	lea    edx,[esi+0x20]
  69bc60:	52                   	push   edx
  69bc61:	56                   	push   esi
  69bc62:	51                   	push   ecx
  69bc63:	8d 5d b8             	lea    ebx,[ebp-0x48]
  69bc66:	8d 54 24 30          	lea    edx,[esp+0x30]
  69bc6a:	52                   	push   edx
  69bc6b:	8b cb                	mov    ecx,ebx
  69bc6d:	ff 50 30             	call   DWORD PTR [eax+0x30]
  69bc70:	8b 03                	mov    eax,DWORD PTR [ebx]
  69bc72:	57                   	push   edi
  69bc73:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  69bc77:	51                   	push   ecx
  69bc78:	8d 56 70             	lea    edx,[esi+0x70]
  69bc7b:	52                   	push   edx
  69bc7c:	56                   	push   esi
  69bc7d:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  69bc81:	51                   	push   ecx
  69bc82:	8b cb                	mov    ecx,ebx
  69bc84:	ff 50 34             	call   DWORD PTR [eax+0x34]
  69bc87:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  69bc8b:	c7 44 24 60 ff ff ff 	mov    DWORD PTR [esp+0x60],0xffffffff
  69bc92:	ff 
  69bc93:	e8 98 e7 db ff       	call   0x45a430
  69bc98:	8b 56 1c             	mov    edx,DWORD PTR [esi+0x1c]
  69bc9b:	83 e2 07             	and    edx,0x7
  69bc9e:	80 fa 03             	cmp    dl,0x3
  69bca1:	75 76                	jne    0x69bd19
  69bca3:	8b 46 7c             	mov    eax,DWORD PTR [esi+0x7c]
  69bca6:	50                   	push   eax
  69bca7:	8d 4c 24 34          	lea    ecx,[esp+0x34]
  69bcab:	e8 b0 d9 04 00       	call   0x6e9660
  69bcb0:	8b 4e 5c             	mov    ecx,DWORD PTR [esi+0x5c]
  69bcb3:	8b 55 b8             	mov    edx,DWORD PTR [ebp-0x48]
  69bcb6:	8d 5e 10             	lea    ebx,[esi+0x10]
  69bcb9:	53                   	push   ebx
  69bcba:	8d 46 20             	lea    eax,[esi+0x20]
  69bcbd:	50                   	push   eax
  69bcbe:	56                   	push   esi
  69bcbf:	51                   	push   ecx
  69bcc0:	8d 7d b8             	lea    edi,[ebp-0x48]
  69bcc3:	8d 44 24 40          	lea    eax,[esp+0x40]
  69bcc7:	50                   	push   eax
  69bcc8:	8b cf                	mov    ecx,edi
  69bcca:	c7 44 24 74 04 00 00 	mov    DWORD PTR [esp+0x74],0x4
  69bcd1:	00 
  69bcd2:	ff 52 38             	call   DWORD PTR [edx+0x38]
  69bcd5:	83 cd ff             	or     ebp,0xffffffff
  69bcd8:	8d 4c 24 30          	lea    ecx,[esp+0x30]
  69bcdc:	89 6c 24 60          	mov    DWORD PTR [esp+0x60],ebp
  69bce0:	e8 4b e7 db ff       	call   0x45a430
  69bce5:	8b 4e 7c             	mov    ecx,DWORD PTR [esi+0x7c]
  69bce8:	51                   	push   ecx
  69bce9:	8d 4c 24 48          	lea    ecx,[esp+0x48]
  69bced:	e8 6e d9 04 00       	call   0x6e9660
  69bcf2:	8b 17                	mov    edx,DWORD PTR [edi]
  69bcf4:	53                   	push   ebx
  69bcf5:	8d 46 70             	lea    eax,[esi+0x70]
  69bcf8:	50                   	push   eax
  69bcf9:	56                   	push   esi
  69bcfa:	8d 4c 24 50          	lea    ecx,[esp+0x50]
  69bcfe:	51                   	push   ecx
  69bcff:	8b cf                	mov    ecx,edi
  69bd01:	c7 44 24 70 05 00 00 	mov    DWORD PTR [esp+0x70],0x5
  69bd08:	00 
  69bd09:	ff 52 3c             	call   DWORD PTR [edx+0x3c]
  69bd0c:	8d 4c 24 44          	lea    ecx,[esp+0x44]
  69bd10:	89 6c 24 60          	mov    DWORD PTR [esp+0x60],ebp
  69bd14:	e8 17 e7 db ff       	call   0x45a430
  69bd19:	5f                   	pop    edi
  69bd1a:	5e                   	pop    esi
  69bd1b:	5b                   	pop    ebx
  69bd1c:	8b 4c 24 4c          	mov    ecx,DWORD PTR [esp+0x4c]
  69bd20:	5d                   	pop    ebp
  69bd21:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  69bd28:	83 c4 54             	add    esp,0x54
  69bd2b:	c2 04 00             	ret    0x4
  69bd2e:	cc                   	int3
  69bd2f:	cc                   	int3
  69bd30:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  69bd34:	56                   	push   esi
  69bd35:	50                   	push   eax
  69bd36:	8b f1                	mov    esi,ecx
  69bd38:	e8 c3 fb ff ff       	call   0x69b900
  69bd3d:	c7 06 08 b4 8a 00    	mov    DWORD PTR [esi],0x8ab408
  69bd43:	c7 46 08 fc b3 8a 00 	mov    DWORD PTR [esi+0x8],0x8ab3fc
  69bd4a:	c7 46 48 f8 b3 8a 00 	mov    DWORD PTR [esi+0x48],0x8ab3f8
  69bd51:	8b c6                	mov    eax,esi
  69bd53:	5e                   	pop    esi
  69bd54:	c2 04 00             	ret    0x4
  69bd57:	cc                   	int3
  69bd58:	cc                   	int3
  69bd59:	cc                   	int3
  69bd5a:	cc                   	int3
  69bd5b:	cc                   	int3
  69bd5c:	cc                   	int3
  69bd5d:	cc                   	int3
  69bd5e:	cc                   	int3
  69bd5f:	cc                   	int3
  69bd60:	83 e9 08             	sub    ecx,0x8
  69bd63:	e9 38 c1 00 00       	jmp    0x6a7ea0
  69bd68:	cc                   	int3
  69bd69:	cc                   	int3
  69bd6a:	cc                   	int3
  69bd6b:	cc                   	int3
  69bd6c:	cc                   	int3
  69bd6d:	cc                   	int3
  69bd6e:	cc                   	int3
  69bd6f:	cc                   	int3
