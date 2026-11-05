
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006dc3f0 <.text+0x2db3f0>:
  6dc3f0:	8b 44 24 04          	mov    0x4(%esp),%eax
  6dc3f4:	8b 0d 10 2d 98 00    	mov    0x982d10,%ecx
  6dc3fa:	50                   	push   %eax
  6dc3fb:	e8 40 b8 ff ff       	call   0x6d7c40
  6dc400:	c3                   	ret
  6dc401:	cc                   	int3
  6dc402:	cc                   	int3
  6dc403:	cc                   	int3
  6dc404:	cc                   	int3
  6dc405:	cc                   	int3
  6dc406:	cc                   	int3
  6dc407:	cc                   	int3
  6dc408:	cc                   	int3
  6dc409:	cc                   	int3
  6dc40a:	cc                   	int3
  6dc40b:	cc                   	int3
  6dc40c:	cc                   	int3
  6dc40d:	cc                   	int3
  6dc40e:	cc                   	int3
  6dc40f:	cc                   	int3
  6dc410:	8b 44 24 04          	mov    0x4(%esp),%eax
  6dc414:	8b 0d 10 2d 98 00    	mov    0x982d10,%ecx
  6dc41a:	50                   	push   %eax
  6dc41b:	e8 f0 ba ff ff       	call   0x6d7f10
  6dc420:	c3                   	ret
  6dc421:	cc                   	int3
  6dc422:	cc                   	int3
  6dc423:	cc                   	int3
  6dc424:	cc                   	int3
  6dc425:	cc                   	int3
  6dc426:	cc                   	int3
  6dc427:	cc                   	int3
  6dc428:	cc                   	int3
  6dc429:	cc                   	int3
  6dc42a:	cc                   	int3
  6dc42b:	cc                   	int3
  6dc42c:	cc                   	int3
  6dc42d:	cc                   	int3
  6dc42e:	cc                   	int3
  6dc42f:	cc                   	int3
  6dc430:	6a ff                	push   $0xffffffff
  6dc432:	68 88 e4 87 00       	push   $0x87e488
  6dc437:	64 a1 00 00 00 00    	mov    %fs:0x0,%eax
  6dc43d:	50                   	push   %eax
  6dc43e:	64 89 25 00 00 00 00 	mov    %esp,%fs:0x0
  6dc445:	51                   	push   %ecx
  6dc446:	56                   	push   %esi
  6dc447:	8b f1                	mov    %ecx,%esi
  6dc449:	89 74 24 04          	mov    %esi,0x4(%esp)
  6dc44d:	89 36                	mov    %esi,(%esi)
  6dc44f:	89 76 04             	mov    %esi,0x4(%esi)
  6dc452:	6a 00                	push   $0x0
  6dc454:	68 e8 fe 8a 00       	push   $0x8afee8
  6dc459:	6a 28                	push   $0x28
  6dc45b:	6a 50                	push   $0x50
  6dc45d:	c7 44 24 20 00 00 00 	movl   $0x0,0x20(%esp)
  6dc464:	00 
  6dc465:	e8 76 9e d8 ff       	call   0x4662e0
  6dc46a:	89 46 08             	mov    %eax,0x8(%esi)
  6dc46d:	a1 40 3a 9a 00       	mov    0x9a3a40,%eax
  6dc472:	83 c4 10             	add    $0x10,%esp
  6dc475:	85 c0                	test   %eax,%eax
  6dc477:	75 0a                	jne    0x6dc483
  6dc479:	c7 05 40 3a 9a 00 f0 	movl   $0x6dc3f0,0x9a3a40
  6dc480:	c3 6d 00 
  6dc483:	a1 44 3a 9a 00       	mov    0x9a3a44,%eax
  6dc488:	85 c0                	test   %eax,%eax
  6dc48a:	8b c6                	mov    %esi,%eax
  6dc48c:	75 0a                	jne    0x6dc498
  6dc48e:	c7 05 44 3a 9a 00 10 	movl   $0x6dc410,0x9a3a44
  6dc495:	c4 6d 00 
  6dc498:	8b 4c 24 08          	mov    0x8(%esp),%ecx
  6dc49c:	5e                   	pop    %esi
  6dc49d:	64 89 0d 00 00 00 00 	mov    %ecx,%fs:0x0
  6dc4a4:	83 c4 10             	add    $0x10,%esp
  6dc4a7:	c3                   	ret
  6dc4a8:	cc                   	int3
  6dc4a9:	cc                   	int3
  6dc4aa:	cc                   	int3
  6dc4ab:	cc                   	int3
  6dc4ac:	cc                   	int3
  6dc4ad:	cc                   	int3
  6dc4ae:	cc                   	int3
  6dc4af:	cc                   	int3
  6dc4b0:	6a ff                	push   $0xffffffff
  6dc4b2:	68 a8 e4 87 00       	push   $0x87e4a8
  6dc4b7:	64 a1 00 00 00 00    	mov    %fs:0x0,%eax
  6dc4bd:	50                   	push   %eax
  6dc4be:	64 89 25 00 00 00 00 	mov    %esp,%fs:0x0
  6dc4c5:	51                   	push   %ecx
  6dc4c6:	56                   	push   %esi
  6dc4c7:	8b f1                	mov    %ecx,%esi
  6dc4c9:	89 74 24 04          	mov    %esi,0x4(%esp)
  6dc4cd:	8b 46 08             	mov    0x8(%esi),%eax
  6dc4d0:	50                   	push   %eax
  6dc4d1:	c7 44 24 14 00 00 00 	movl   $0x0,0x14(%esp)
  6dc4d8:	00 
  6dc4d9:	e8 52 9e d8 ff       	call   0x466330
  6dc4de:	83 c4 04             	add    $0x4,%esp
  6dc4e1:	8b ce                	mov    %esi,%ecx
  6dc4e3:	c7 46 08 00 00 00 00 	movl   $0x0,0x8(%esi)
  6dc4ea:	c7 44 24 10 ff ff ff 	movl   $0xffffffff,0x10(%esp)
  6dc4f1:	ff 
  6dc4f2:	e8 09 d5 ff ff       	call   0x6d9a00
  6dc4f7:	8b 4c 24 08          	mov    0x8(%esp),%ecx
  6dc4fb:	5e                   	pop    %esi
  6dc4fc:	64                   	fs
  6dc4fd:	89                   	.byte 0x89
  6dc4fe:	0d                   	.byte 0xd
	...
