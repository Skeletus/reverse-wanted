
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006fc3a0 <.text+0x2fb3a0>:
  6fc3a0:	6a ff                	push   0xffffffff
  6fc3a2:	68 e1 f5 87 00       	push   0x87f5e1
  6fc3a7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6fc3ad:	50                   	push   eax
  6fc3ae:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6fc3b5:	51                   	push   ecx
  6fc3b6:	a1 78 2b 98 00       	mov    eax,ds:0x982b78
  6fc3bb:	56                   	push   esi
  6fc3bc:	57                   	push   edi
  6fc3bd:	33 f6                	xor    esi,esi
  6fc3bf:	56                   	push   esi
  6fc3c0:	6a 20                	push   0x20
  6fc3c2:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6fc3c7:	c7 05 ec 8d 98 00 00 	mov    DWORD PTR ds:0x988dec,0x0
  6fc3ce:	00 00 00 
  6fc3d1:	a3 e8 8d 98 00       	mov    ds:0x988de8,eax
  6fc3d6:	c7 05 d8 85 98 00 00 	mov    DWORD PTR ds:0x9885d8,0x0
  6fc3dd:	00 00 00 
  6fc3e0:	89 35 d4 85 98 00    	mov    DWORD PTR ds:0x9885d4,esi
  6fc3e6:	e8 e5 65 ed ff       	call   0x5d29d0
  6fc3eb:	89 44 24 08          	mov    DWORD PTR [esp+0x8],eax
  6fc3ef:	3b c6                	cmp    eax,esi
  6fc3f1:	89 74 24 14          	mov    DWORD PTR [esp+0x14],esi
  6fc3f5:	74 07                	je     0x6fc3fe
  6fc3f7:	8b c8                	mov    ecx,eax
  6fc3f9:	e8 32 ff ff ff       	call   0x6fc330
  6fc3fe:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  6fc402:	c7 44 24 14 ff ff ff 	mov    DWORD PTR [esp+0x14],0xffffffff
  6fc409:	ff 
  6fc40a:	89 0d 04 8e 98 00    	mov    DWORD PTR ds:0x988e04,ecx
  6fc410:	e8 eb 0d ff ff       	call   0x6ed200
  6fc415:	8b c8                	mov    ecx,eax
  6fc417:	e8 54 7a f3 ff       	call   0x633e70
