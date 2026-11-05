
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00662a28 <.text+0x261a28>:
  662a28:	39 3d 64 60 92 00    	cmp    DWORD PTR ds:0x926064,edi
  662a2e:	c7 44 24 14 ff ff ff 	mov    DWORD PTR [esp+0x14],0xffffffff
  662a35:	ff 
  662a36:	74 10                	je     0x662a48
  662a38:	a1 7c 60 92 00       	mov    eax,ds:0x92607c
  662a3d:	33 c9                	xor    ecx,ecx
  662a3f:	3b c7                	cmp    eax,edi
  662a41:	0f 95 c1             	setne  cl
  662a44:	8b f1                	mov    esi,ecx
  662a46:	eb 31                	jmp    0x662a79
  662a48:	b9 a0 0f 9b 00       	mov    ecx,0x9b0fa0
  662a4d:	e8 ce 2b 0d 00       	call   0x735620
  662a52:	84 c0                	test   al,al
  662a54:	74 07                	je     0x662a5d
  662a56:	be 02 00 00 00       	mov    esi,0x2
  662a5b:	eb 1c                	jmp    0x662a79
  662a5d:	a1 90 cf 91 00       	mov    eax,ds:0x91cf90
  662a62:	f6 80 2c 01 00 00 04 	test   BYTE PTR [eax+0x12c],0x4
  662a69:	74 0c                	je     0x662a77
  662a6b:	80 38 02             	cmp    BYTE PTR [eax],0x2
  662a6e:	75 07                	jne    0x662a77
  662a70:	be 01 00 00 00       	mov    esi,0x1
  662a75:	eb 02                	jmp    0x662a79
  662a77:	33 f6                	xor    esi,esi
  662a79:	b9 a0 0f 9b 00       	mov    ecx,0x9b0fa0
  662a7e:	e8 9d 2b 0d 00       	call   0x735620
  662a83:	84 c0                	test   al,al
  662a85:	74 07                	je     0x662a8e
  662a87:	b8 54 8f 8a 00       	mov    eax,0x8a8f54
  662a8c:	eb 2e                	jmp    0x662abc
  662a8e:	39 3d 64 60 92 00    	cmp    DWORD PTR ds:0x926064,edi
  662a94:	75 21                	jne    0x662ab7
  662a96:	a1 90 cf 91 00       	mov    eax,ds:0x91cf90
  662a9b:	f6 80 2c 01 00 00 04 	test   BYTE PTR [eax+0x12c],0x4
  662aa2:	74 05                	je     0x662aa9
  662aa4:	80 38 02             	cmp    BYTE PTR [eax],0x2
  662aa7:	74 0e                	je     0x662ab7
  662aa9:	f6 80 2c 01 00 00 01 	test   BYTE PTR [eax+0x12c],0x1
  662ab0:	b8 48 8f 8a 00       	mov    eax,0x8a8f48
  662ab5:	75 05                	jne    0x662abc
  662ab7:	b8 3c 8f 8a 00       	mov    eax,0x8a8f3c
  662abc:	56                   	push   esi
  662abd:	51                   	push   ecx
  662abe:	89 64 24 10          	mov    DWORD PTR [esp+0x10],esp
  662ac2:	8b f4                	mov    esi,esp
  662ac4:	50                   	push   eax
  662ac5:	e8 76 97 f6 ff       	call   0x5cc240
  662aca:	83 c4 04             	add    esp,0x4
  662acd:	89 06                	mov    DWORD PTR [esi],eax
  662acf:	e8 cc 98 09 00       	call   0x6fc3a0
  662ad4:	83 c4 08             	add    esp,0x8
