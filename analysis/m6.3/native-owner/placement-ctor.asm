
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0067bc20 <.text+0x27ac20>:
  67bc20:	6a ff                	push   0xffffffff
  67bc22:	68 b6 ad 87 00       	push   0x87adb6
  67bc27:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  67bc2d:	50                   	push   eax
  67bc2e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  67bc35:	51                   	push   ecx
  67bc36:	55                   	push   ebp
  67bc37:	8b 6c 24 18          	mov    ebp,DWORD PTR [esp+0x18]
  67bc3b:	8b 45 2c             	mov    eax,DWORD PTR [ebp+0x2c]
  67bc3e:	56                   	push   esi
  67bc3f:	57                   	push   edi
  67bc40:	8b f1                	mov    esi,ecx
  67bc42:	50                   	push   eax
  67bc43:	89 74 24 10          	mov    DWORD PTR [esp+0x10],esi
  67bc47:	e8 44 80 0a 00       	call   0x723c90
  67bc4c:	8b f8                	mov    edi,eax
  67bc4e:	83 c4 04             	add    esp,0x4
  67bc51:	85 ff                	test   edi,edi
  67bc53:	74 34                	je     0x67bc89
  67bc55:	0f bf 0f             	movsx  ecx,WORD PTR [edi]
  67bc58:	51                   	push   ecx
  67bc59:	e8 22 81 0a 00       	call   0x723d80
  67bc5e:	83 c4 04             	add    esp,0x4
  67bc61:	85 c0                	test   eax,eax
  67bc63:	74 24                	je     0x67bc89
  67bc65:	0f bf 4f 02          	movsx  ecx,WORD PTR [edi+0x2]
  67bc69:	8b 50 20             	mov    edx,DWORD PTR [eax+0x20]
  67bc6c:	c1 e1 06             	shl    ecx,0x6
  67bc6f:	03 ca                	add    ecx,edx
  67bc71:	74 16                	je     0x67bc89
  67bc73:	0f bf 49 3e          	movsx  ecx,WORD PTR [ecx+0x3e]
  67bc77:	8b 40 18             	mov    eax,DWORD PTR [eax+0x18]
  67bc7a:	8d 14 c9             	lea    edx,[ecx+ecx*8]
  67bc7d:	8d 04 d0             	lea    eax,[eax+edx*8]
  67bc80:	85 c0                	test   eax,eax
  67bc82:	74 05                	je     0x67bc89
  67bc84:	8b 40 44             	mov    eax,DWORD PTR [eax+0x44]
  67bc87:	eb 02                	jmp    0x67bc8b
  67bc89:	33 c0                	xor    eax,eax
  67bc8b:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  67bc8f:	8b 54 24 24          	mov    edx,DWORD PTR [esp+0x24]
  67bc93:	6a 00                	push   0x0
  67bc95:	6a 00                	push   0x0
  67bc97:	50                   	push   eax
  67bc98:	51                   	push   ecx
  67bc99:	6a 00                	push   0x0
  67bc9b:	51                   	push   ecx
  67bc9c:	8b c4                	mov    eax,esp
  67bc9e:	89 64 24 38          	mov    DWORD PTR [esp+0x38],esp
  67bca2:	52                   	push   edx
  67bca3:	51                   	push   ecx
  67bca4:	c7 00 79 df 56 97    	mov    DWORD PTR [eax],0x9756df79
  67bcaa:	8b c4                	mov    eax,esp
  67bcac:	89 64 24 40          	mov    DWORD PTR [esp+0x40],esp
  67bcb0:	50                   	push   eax
  67bcb1:	8b cd                	mov    ecx,ebp
  67bcb3:	e8 78 fa fe ff       	call   0x66b730
  67bcb8:	8b ce                	mov    ecx,esi
  67bcba:	e8 01 66 ff ff       	call   0x6722c0
  67bcbf:	85 f6                	test   esi,esi
  67bcc1:	c7 44 24 18 00 00 00 	mov    DWORD PTR [esp+0x18],0x0
  67bcc8:	00 
  67bcc9:	74 05                	je     0x67bcd0
  67bccb:	8d 4e 10             	lea    ecx,[esi+0x10]
  67bcce:	eb 02                	jmp    0x67bcd2
  67bcd0:	33 c9                	xor    ecx,ecx
  67bcd2:	8d be e4 00 00 00    	lea    edi,[esi+0xe4]
  67bcd8:	57                   	push   edi
  67bcd9:	68 e0 0f 62 00       	push   0x620fe0
  67bcde:	c7 07 70 09 89 00    	mov    DWORD PTR [edi],0x890970
  67bce4:	89 4f 04             	mov    DWORD PTR [edi+0x4],ecx
  67bce7:	e8 44 bc f5 ff       	call   0x5d7930
  67bcec:	c7 07 a0 93 8a 00    	mov    DWORD PTR [edi],0x8a93a0
  67bcf2:	b0 01                	mov    al,0x1
  67bcf4:	88 44 24 18          	mov    BYTE PTR [esp+0x18],al
  67bcf8:	88 86 ec 00 00 00    	mov    BYTE PTR [esi+0xec],al
  67bcfe:	8a 44 24 2c          	mov    al,BYTE PTR [esp+0x2c]
  67bd02:	84 c0                	test   al,al
  67bd04:	c7 06 7c 9e 8a 00    	mov    DWORD PTR [esi],0x8a9e7c
  67bd0a:	c7 46 08 74 9e 8a 00 	mov    DWORD PTR [esi+0x8],0x8a9e74
  67bd11:	c7 46 2c 58 9e 8a 00 	mov    DWORD PTR [esi+0x2c],0x8a9e58
  67bd18:	c7 46 34 d8 9d 8a 00 	mov    DWORD PTR [esi+0x34],0x8a9dd8
  67bd1f:	c7                   	.byte 0xc7
