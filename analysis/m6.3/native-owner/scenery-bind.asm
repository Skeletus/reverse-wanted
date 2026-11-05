
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00681540 <.text+0x280540>:
  681540:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  681546:	6a ff                	push   0xffffffff
  681548:	68 42 b5 87 00       	push   0x87b542
  68154d:	50                   	push   eax
  68154e:	a1 7c 61 92 00       	mov    eax,ds:0x92617c
  681553:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  68155a:	83 ec 10             	sub    esp,0x10
  68155d:	3d 00 08 00 00       	cmp    eax,0x800
  681562:	53                   	push   ebx
  681563:	56                   	push   esi
  681564:	57                   	push   edi
  681565:	0f 83 9f 00 00 00    	jae    0x68160a
  68156b:	8b 5c 24 2c          	mov    ebx,DWORD PTR [esp+0x2c]
  68156f:	8b 43 24             	mov    eax,DWORD PTR [ebx+0x24]
  681572:	51                   	push   ecx
  681573:	8b cc                	mov    ecx,esp
  681575:	89 01                	mov    DWORD PTR [ecx],eax
  681577:	b9 b8 c5 92 00       	mov    ecx,0x92c5b8
  68157c:	e8 bf fd ff ff       	call   0x681340
  681581:	85 c0                	test   eax,eax
  681583:	0f 84 81 00 00 00    	je     0x68160a
  681589:	83 78 04 01          	cmp    DWORD PTR [eax+0x4],0x1
  68158d:	7c 7b                	jl     0x68160a
  68158f:	8d 70 10             	lea    esi,[eax+0x10]
  681592:	85 f6                	test   esi,esi
  681594:	74 74                	je     0x68160a
  681596:	8b 7c 24 30          	mov    edi,DWORD PTR [esp+0x30]
  68159a:	85 ff                	test   edi,edi
  68159c:	74 6c                	je     0x68160a
  68159e:	85 f6                	test   esi,esi
  6815a0:	74 68                	je     0x68160a
  6815a2:	8d 44 24 10          	lea    eax,[esp+0x10]
  6815a6:	50                   	push   eax
  6815a7:	8b ce                	mov    ecx,esi
  6815a9:	e8 72 6f fe ff       	call   0x668520
  6815ae:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  6815b2:	51                   	push   ecx
  6815b3:	e8 68 04 d8 ff       	call   0x401a20
  6815b8:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  6815be:	83 c4 04             	add    esp,0x4
  6815c1:	df e0                	fnstsw ax
  6815c3:	f6 c4 41             	test   ah,0x41
  6815c6:	7b 42                	jnp    0x68160a
  6815c8:	6a 00                	push   0x0
  6815ca:	68 f4 00 00 00       	push   0xf4
  6815cf:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6815d4:	e8 f7 13 f5 ff       	call   0x5d29d0
  6815d9:	89 44 24 0c          	mov    DWORD PTR [esp+0xc],eax
  6815dd:	85 c0                	test   eax,eax
  6815df:	c7 44 24 24 00 00 00 	mov    DWORD PTR [esp+0x24],0x0
  6815e6:	00 
  6815e7:	74 21                	je     0x68160a
  6815e9:	8b 54 24 34          	mov    edx,DWORD PTR [esp+0x34]
  6815ed:	52                   	push   edx
  6815ee:	57                   	push   edi
  6815ef:	56                   	push   esi
  6815f0:	53                   	push   ebx
  6815f1:	8b c8                	mov    ecx,eax
  6815f3:	e8 28 a6 ff ff       	call   0x67bc20
  6815f8:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  6815fc:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  681603:	5f                   	pop    edi
  681604:	5e                   	pop    esi
  681605:	5b                   	pop    ebx
  681606:	83 c4 1c             	add    esp,0x1c
  681609:	c3                   	ret
  68160a:	8b 4c 24 1c          	mov    ecx,DWORD PTR [esp+0x1c]
  68160e:	5f                   	pop    edi
  68160f:	5e                   	pop    esi
  681610:	33 c0                	xor    eax,eax
  681612:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  681619:	5b                   	pop    ebx
  68161a:	83 c4 1c             	add    esp,0x1c
  68161d:	c3                   	ret
  68161e:	cc                   	int3
  68161f:	cc                   	int3
  681620:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  681624:	56                   	push   esi
  681625:	8b f1                	mov    esi,ecx
  681627:	85 46 34             	test   DWORD PTR [esi+0x34],eax
  68162a:	75 49                	jne    0x681675
  68162c:	8b 4e 2c             	mov    ecx,DWORD PTR [esi+0x2c]
  68162f:	51                   	push   ecx
  681630:	e8 5b 26 0a 00       	call   0x723c90
  681635:	83 c4 04             	add    esp,0x4
  681638:	85 c0                	test   eax,eax
  68163a:	74 0b                	je     0x681647
  68163c:	80 60 04 ef          	and    BYTE PTR [eax+0x4],0xef
  681640:	8b c8                	mov    ecx,eax
  681642:	e8 d9 72 0a 00       	call   0x728920
  681647:	8b 46 28             	mov    eax,DWORD PTR [esi+0x28]
  68164a:	8b 0d 80 61 92 00    	mov    ecx,DWORD PTR ds:0x926180
  681650:	50                   	push   eax
  681651:	e8 0a 43 dd ff       	call   0x455960
  681656:	85 c0                	test   eax,eax
  681658:	74 14                	je     0x68166e
  68165a:	8b 54 24 0c          	mov    edx,DWORD PTR [esp+0xc]
  68165e:	52                   	push   edx
  68165f:	50                   	push   eax
  681660:	56                   	push   esi
  681661:	e8 da fe ff ff       	call   0x681540
  681666:	83 c4 0c             	add    esp,0xc
  681669:	89 46 38             	mov    DWORD PTR [esi+0x38],eax
  68166c:	eb 07                	jmp    0x681675
  68166e:	c7 46 38 00 00 00 00 	mov    DWORD PTR [esi+0x38],0x0
  681675:	8b 46 38             	mov    eax,DWORD PTR [esi+0x38]
  681678:	85 c0                	test   eax,eax
  68167a:	75 1b                	jne    0x681697
  68167c:	8b 46 2c             	mov    eax,DWORD PTR [esi+0x2c]
  68167f:	50                   	push   eax
  681680:	e8 0b 26 0a 00       	call   0x723c90
  681685:	83 c4 04             	add    esp,0x4
  681688:	85 c0                	test   eax,eax
  68168a:	74 0b                	je     0x681697
  68168c:	80 48 04 10          	or     BYTE PTR [eax+0x4],0x10
  681690:	8b c8                	mov    ecx,eax
  681692:	e8 89 72 0a 00       	call   0x728920
  681697:	5e                   	pop    esi
  681698:	c2 08 00             	ret    0x8
  68169b:	cc                   	int3
  68169c:	cc                   	int3
  68169d:	cc                   	int3
  68169e:	cc                   	int3
  68169f:	cc                   	int3
  6816a0:	8b 44 24 08          	mov    eax,DWORD PTR [esp+0x8]
  6816a4:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  6816a8:	50                   	push   eax
  6816a9:	51                   	push   ecx
  6816aa:	e8 61 fd ff ff       	call   0x681410
  6816af:	83 c4 08             	add    esp,0x8
  6816b2:	85 c0                	test   eax,eax
  6816b4:	74 06                	je     0x6816bc
  6816b6:	05 e4 00 00 00       	add    eax,0xe4
  6816bb:	c3                   	ret
  6816bc:	33 c0                	xor    eax,eax
  6816be:	c3                   	ret
  6816bf:	cc                   	int3
