
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

007311f0 <.text+0x3301f0>:
  7311f0:	64 a1 00 00 00 00    	mov    %fs:0x0,%eax
  7311f6:	6a ff                	push   $0xffffffff
  7311f8:	68 e6 06 88 00       	push   $0x8806e6
  7311fd:	50                   	push   %eax
  7311fe:	64 89 25 00 00 00 00 	mov    %esp,%fs:0x0
  731205:	83 ec 0c             	sub    $0xc,%esp
  731208:	55                   	push   %ebp
  731209:	8b 6c 24 20          	mov    0x20(%esp),%ebp
  73120d:	8b 45 00             	mov    0x0(%ebp),%eax
  731210:	3d 08 41 03 00       	cmp    $0x34108,%eax
  731215:	75 33                	jne    0x73124a
  731217:	8d 45 08             	lea    0x8(%ebp),%eax
  73121a:	a3 64 3a 9a 00       	mov    %eax,0x9a3a64
  73121f:	b8 ab aa aa aa       	mov    $0xaaaaaaab,%eax
  731224:	f7 65 04             	mull   0x4(%ebp)
  731227:	c1 ea 02             	shr    $0x2,%edx
  73122a:	89 15 68 3a 9a 00    	mov    %edx,0x9a3a68
  731230:	e8 bb 29 ff ff       	call   0x723bf0
  731235:	b8 01 00 00 00       	mov    $0x1,%eax
  73123a:	5d                   	pop    %ebp
  73123b:	8b 4c 24 0c          	mov    0xc(%esp),%ecx
  73123f:	64 89 0d 00 00 00 00 	mov    %ecx,%fs:0x0
  731246:	83 c4 18             	add    $0x18,%esp
  731249:	c3                   	ret
  73124a:	3d 00 41 03 80       	cmp    $0x80034100,%eax
  73124f:	53                   	push   %ebx
  731250:	56                   	push   %esi
  731251:	57                   	push   %edi
  731252:	0f 85 24 03 00 00    	jne    0x73157c
  731258:	8b 4d 04             	mov    0x4(%ebp),%ecx
  73125b:	8d 7d 08             	lea    0x8(%ebp),%edi
  73125e:	8d 6c 29 08          	lea    0x8(%ecx,%ebp,1),%ebp
  731262:	33 f6                	xor    %esi,%esi
  731264:	3b fd                	cmp    %ebp,%edi
  731266:	89 6c 24 18          	mov    %ebp,0x18(%esp)
  73126a:	0f 84 ad 01 00 00    	je     0x73141d
  731270:	8b 07                	mov    (%edi),%eax
  731272:	3d 01 41 03 00       	cmp    $0x34101,%eax
  731277:	75 68                	jne    0x7312e1
  731279:	8d 77 17             	lea    0x17(%edi),%esi
  73127c:	83 e6 f0             	and    $0xfffffff0,%esi
  73127f:	8b 56 0c             	mov    0xc(%esi),%edx
  731282:	52                   	push   %edx
  731283:	b9 50 3b 9a 00       	mov    $0x9a3b50,%ecx
  731288:	e8 53 87 ff ff       	call   0x7299e0
  73128d:	89 70 04             	mov    %esi,0x4(%eax)
  731290:	8b 4e 0c             	mov    0xc(%esi),%ecx
  731293:	b8 1f 85 eb 51       	mov    $0x51eb851f,%eax
  731298:	f7 e9                	imul   %ecx
  73129a:	c1 fa 05             	sar    $0x5,%edx
  73129d:	8b c2                	mov    %edx,%eax
  73129f:	c1 e8 1f             	shr    $0x1f,%eax
  7312a2:	03 c2                	add    %edx,%eax
  7312a4:	04 40                	add    $0x40,%al
  7312a6:	3c 5a                	cmp    $0x5a,%al
  7312a8:	75 1c                	jne    0x7312c6
  7312aa:	a1 78 a4 9a 00       	mov    0x9aa478,%eax
  7312af:	89 35 78 a4 9a 00    	mov    %esi,0x9aa478
  7312b5:	89 70 04             	mov    %esi,0x4(%eax)
  7312b8:	c7 46 04 78 a4 9a 00 	movl   $0x9aa478,0x4(%esi)
  7312bf:	89 06                	mov    %eax,(%esi)
  7312c1:	e9 44 01 00 00       	jmp    0x73140a
  7312c6:	a1 7c a4 9a 00       	mov    0x9aa47c,%eax
  7312cb:	89 30                	mov    %esi,(%eax)
  7312cd:	89 35 7c a4 9a 00    	mov    %esi,0x9aa47c
  7312d3:	89 46 04             	mov    %eax,0x4(%esi)
  7312d6:	c7 06 78 a4 9a 00    	movl   $0x9aa478,(%esi)
  7312dc:	e9 29 01 00 00       	jmp    0x73140a
  7312e1:	3d 02 41 03 00       	cmp    $0x34102,%eax
  7312e6:	75 7b                	jne    0x731363
  7312e8:	8d 4f 08             	lea    0x8(%edi),%ecx
  7312eb:	89 4e 18             	mov    %ecx,0x18(%esi)
  7312ee:	8b 4f 04             	mov    0x4(%edi),%ecx
  7312f1:	b8 39 8e e3 38       	mov    $0x38e38e39,%eax
  7312f6:	f7 e1                	mul    %ecx
  7312f8:	c1 ea 04             	shr    $0x4,%edx
  7312fb:	85 d2                	test   %edx,%edx
  7312fd:	89 56 1c             	mov    %edx,0x1c(%esi)
  731300:	c7 44 24 2c 00 00 00 	movl   $0x0,0x2c(%esp)
  731307:	00 
  731308:	0f 8e fc 00 00 00    	jle    0x73140a
  73130e:	33 db                	xor    %ebx,%ebx
  731310:	8b 6e 18             	mov    0x18(%esi),%ebp
  731313:	8b 44 1d 40          	mov    0x40(%ebp,%ebx,1),%eax
  731317:	03 eb                	add    %ebx,%ebp
  731319:	85 c0                	test   %eax,%eax
  73131b:	74 2e                	je     0x73134b
  73131d:	8d 54 24 14          	lea    0x14(%esp),%edx
  731321:	89 44 24 14          	mov    %eax,0x14(%esp)
  731325:	52                   	push   %edx
  731326:	8d 44 24 14          	lea    0x14(%esp),%eax
  73132a:	50                   	push   %eax
  73132b:	b9 c4 a4 9a 00       	mov    $0x9aa4c4,%ecx
  731330:	e8 4b d1 ff ff       	call   0x72e480
  731335:	8b 44 24 10          	mov    0x10(%esp),%eax
  731339:	3b 05 c8 a4 9a 00    	cmp    0x9aa4c8,%eax
  73133f:	74 05                	je     0x731346
  731341:	8b 40 10             	mov    0x10(%eax),%eax
  731344:	eb 02                	jmp    0x731348
  731346:	33 c0                	xor    %eax,%eax
  731348:	89 45 44             	mov    %eax,0x44(%ebp)
  73134b:	8b 44 24 2c          	mov    0x2c(%esp),%eax
  73134f:	8b 4e 1c             	mov    0x1c(%esi),%ecx
  731352:	40                   	inc    %eax
  731353:	83 c3 48             	add    $0x48,%ebx
  731356:	3b c1                	cmp    %ecx,%eax
  731358:	89 44 24 2c          	mov    %eax,0x2c(%esp)
  73135c:	7c b2                	jl     0x731310
  73135e:	e9 a7 00 00 00       	jmp    0x73140a
  731363:	3d 03 41 03 00       	cmp    $0x34103,%eax
  731368:	75 22                	jne    0x73138c
  73136a:	8d 47 17             	lea    0x17(%edi),%eax
  73136d:	8b c8                	mov    %eax,%ecx
  73136f:	83 e1 f0             	and    $0xfffffff0,%ecx
  731372:	83 e0 f0             	and    $0xfffffff0,%eax
  731375:	89 4e 20             	mov    %ecx,0x20(%esi)
  731378:	8b 57 04             	mov    0x4(%edi),%edx
  73137b:	2b d0                	sub    %eax,%edx
  73137d:	8d 44 3a 08          	lea    0x8(%edx,%edi,1),%eax
  731381:	c1 e8 06             	shr    $0x6,%eax
  731384:	89 46 24             	mov    %eax,0x24(%esi)
  731387:	e9 7e 00 00 00       	jmp    0x73140a
  73138c:	3d 05 41 03 00       	cmp    $0x34105,%eax
  731391:	75 18                	jne    0x7313ab
  731393:	8d 4f 08             	lea    0x8(%edi),%ecx
  731396:	89 4e 28             	mov    %ecx,0x28(%esi)
  731399:	8b 4f 04             	mov    0x4(%edi),%ecx
  73139c:	b8 39 8e e3 38       	mov    $0x38e38e39,%eax
  7313a1:	f7 e1                	mul    %ecx
  7313a3:	c1 ea 03             	shr    $0x3,%edx
  7313a6:	89 56 2c             	mov    %edx,0x2c(%esi)
  7313a9:	eb 5f                	jmp    0x73140a
  7313ab:	3d 06 41 03 00       	cmp    $0x34106,%eax
  7313b0:	75 42                	jne    0x7313f4
  7313b2:	8b 47 04             	mov    0x4(%edi),%eax
  7313b5:	c1 e8 02             	shr    $0x2,%eax
  7313b8:	8b d8                	mov    %eax,%ebx
  7313ba:	33 ed                	xor    %ebp,%ebp
  7313bc:	85 db                	test   %ebx,%ebx
  7313be:	7e 4a                	jle    0x73140a
  7313c0:	0f b7 44 af 08       	movzwl 0x8(%edi,%ebp,4),%eax
  7313c5:	8d 14 40             	lea    (%eax,%eax,2),%edx
  7313c8:	a1 64 3a 9a 00       	mov    0x9a3a64,%eax
  7313cd:	8d 0c 50             	lea    (%eax,%edx,2),%ecx
  7313d0:	0f b7 54 af 0a       	movzwl 0xa(%edi,%ebp,4),%edx
  7313d5:	0f bf 41 02          	movswl 0x2(%ecx),%eax
  7313d9:	3b c2                	cmp    %edx,%eax
  7313db:	75 10                	jne    0x7313ed
  7313dd:	0f bf 11             	movswl (%ecx),%edx
  7313e0:	8b 46 0c             	mov    0xc(%esi),%eax
  7313e3:	3b d0                	cmp    %eax,%edx
  7313e5:	75 06                	jne    0x7313ed
  7313e7:	56                   	push   %esi
  7313e8:	e8 63 74 ff ff       	call   0x728850
  7313ed:	45                   	inc    %ebp
  7313ee:	3b eb                	cmp    %ebx,%ebp
  7313f0:	7c ce                	jl     0x7313c0
  7313f2:	eb 16                	jmp    0x73140a
  7313f4:	3d 07 41 03 00       	cmp    $0x34107,%eax
  7313f9:	75 0f                	jne    0x73140a
  7313fb:	8d 47 08             	lea    0x8(%edi),%eax
  7313fe:	89 46 30             	mov    %eax,0x30(%esi)
  731401:	8b 47 04             	mov    0x4(%edi),%eax
  731404:	c1 e8 07             	shr    $0x7,%eax
  731407:	89 46 34             	mov    %eax,0x34(%esi)
  73140a:	8b 4f 04             	mov    0x4(%edi),%ecx
  73140d:	8b 44 24 18          	mov    0x18(%esp),%eax
  731411:	8d 7c 0f 08          	lea    0x8(%edi,%ecx,1),%edi
  731415:	3b f8                	cmp    %eax,%edi
  731417:	0f 85 53 fe ff ff    	jne    0x731270
  73141d:	8b 0d 60 58 92 00    	mov    0x925860,%ecx
  731423:	33 c0                	xor    %eax,%eax
  731425:	3b c8                	cmp    %eax,%ecx
  731427:	0f 85 34 01 00 00    	jne    0x731561
  73142d:	39 46 1c             	cmp    %eax,0x1c(%esi)
  731430:	89 44 24 10          	mov    %eax,0x10(%esp)
  731434:	0f 8e 18 01 00 00    	jle    0x731552
  73143a:	89 44 24 14          	mov    %eax,0x14(%esp)
  73143e:	8b ff                	mov    %edi,%edi
  731440:	8b 6e 18             	mov    0x18(%esi),%ebp
  731443:	03 6c 24 14          	add    0x14(%esp),%ebp
  731447:	8d 55 18             	lea    0x18(%ebp),%edx
  73144a:	33 db                	xor    %ebx,%ebx
  73144c:	89 54 24 2c          	mov    %edx,0x2c(%esp)
  731450:	8b 44 24 2c          	mov    0x2c(%esp),%eax
  731454:	8b 38                	mov    (%eax),%edi
  731456:	85 ff                	test   %edi,%edi
  731458:	0f 84 9e 00 00 00    	je     0x7314fc
  73145e:	81 ff bb ed 43 be    	cmp    $0xbe43edbb,%edi
  731464:	0f 84 92 00 00 00    	je     0x7314fc
  73146a:	81 ff 74 01 f7 90    	cmp    $0x90f70174,%edi
  731470:	0f 84 86 00 00 00    	je     0x7314fc
  731476:	33 c9                	xor    %ecx,%ecx
  731478:	85 db                	test   %ebx,%ebx
  73147a:	7e 21                	jle    0x73149d
  73147c:	8d 55 28             	lea    0x28(%ebp),%edx
  73147f:	90                   	nop
  731480:	8b 02                	mov    (%edx),%eax
  731482:	85 c0                	test   %eax,%eax
  731484:	74 05                	je     0x73148b
  731486:	39 78 08             	cmp    %edi,0x8(%eax)
  731489:	74 0a                	je     0x731495
  73148b:	41                   	inc    %ecx
  73148c:	83 c2 04             	add    $0x4,%edx
  73148f:	3b cb                	cmp    %ebx,%ecx
  731491:	7c ed                	jl     0x731480
  731493:	eb 08                	jmp    0x73149d
  731495:	8b 7c 8d 28          	mov    0x28(%ebp,%ecx,4),%edi
  731499:	85 ff                	test   %edi,%edi
  73149b:	75 58                	jne    0x7314f5
  73149d:	8b 0d b4 5f 91 00    	mov    0x915fb4,%ecx
  7314a3:	51                   	push   %ecx
  7314a4:	e8 97 4e d3 ff       	call   0x466340
  7314a9:	8b f8                	mov    %eax,%edi
  7314ab:	83 c4 04             	add    $0x4,%esp
  7314ae:	89 7c 24 18          	mov    %edi,0x18(%esp)
  7314b2:	85 ff                	test   %edi,%edi
  7314b4:	c7 44 24 24 00 00 00 	movl   $0x0,0x24(%esp)
  7314bb:	00 
  7314bc:	74 18                	je     0x7314d6
  7314be:	8b 54 24 2c          	mov    0x2c(%esp),%edx
  7314c2:	8b 02                	mov    (%edx),%eax
  7314c4:	33 c9                	xor    %ecx,%ecx
  7314c6:	89 4f 08             	mov    %ecx,0x8(%edi)
  7314c9:	89 4f 0c             	mov    %ecx,0xc(%edi)
  7314cc:	50                   	push   %eax
  7314cd:	8b cf                	mov    %edi,%ecx
  7314cf:	e8 1c 56 dd ff       	call   0x506af0
  7314d4:	eb 02                	jmp    0x7314d8
  7314d6:	33 ff                	xor    %edi,%edi
  7314d8:	a1 38 3a 9a 00       	mov    0x9a3a38,%eax
  7314dd:	85 c0                	test   %eax,%eax
  7314df:	c7 44 24 24 ff ff ff 	movl   $0xffffffff,0x24(%esp)
  7314e6:	ff 
  7314e7:	74 0c                	je     0x7314f5
  7314e9:	8b 4c 24 10          	mov    0x10(%esp),%ecx
  7314ed:	57                   	push   %edi
  7314ee:	51                   	push   %ecx
  7314ef:	56                   	push   %esi
  7314f0:	ff d0                	call   *%eax
  7314f2:	83 c4 0c             	add    $0xc,%esp
  7314f5:	8b 54 24 2c          	mov    0x2c(%esp),%edx
  7314f9:	89 7a 10             	mov    %edi,0x10(%edx)
  7314fc:	8b 4c 24 2c          	mov    0x2c(%esp),%ecx
  731500:	43                   	inc    %ebx
  731501:	83 c1 04             	add    $0x4,%ecx
  731504:	83 fb 04             	cmp    $0x4,%ebx
  731507:	89 4c 24 2c          	mov    %ecx,0x2c(%esp)
  73150b:	0f 8c 3f ff ff ff    	jl     0x731450
  731511:	8b 45 30             	mov    0x30(%ebp),%eax
  731514:	85 c0                	test   %eax,%eax
  731516:	75 0a                	jne    0x731522
  731518:	8b 45 2c             	mov    0x2c(%ebp),%eax
  73151b:	85 c0                	test   %eax,%eax
  73151d:	74 03                	je     0x731522
  73151f:	89 45 30             	mov    %eax,0x30(%ebp)
  731522:	8b 45 28             	mov    0x28(%ebp),%eax
  731525:	85 c0                	test   %eax,%eax
  731527:	75 0a                	jne    0x731533
  731529:	8b 45 2c             	mov    0x2c(%ebp),%eax
  73152c:	85 c0                	test   %eax,%eax
  73152e:	74 03                	je     0x731533
  731530:	89 45 28             	mov    %eax,0x28(%ebp)
  731533:	8b 44 24 10          	mov    0x10(%esp),%eax
  731537:	8b 54 24 14          	mov    0x14(%esp),%edx
  73153b:	8b 4e 1c             	mov    0x1c(%esi),%ecx
  73153e:	40                   	inc    %eax
  73153f:	83 c2 48             	add    $0x48,%edx
  731542:	3b c1                	cmp    %ecx,%eax
  731544:	89 44 24 10          	mov    %eax,0x10(%esp)
  731548:	89 54 24 14          	mov    %edx,0x14(%esp)
  73154c:	0f 8c ee fe ff ff    	jl     0x731440
  731552:	a1 40 3a 9a 00       	mov    0x9a3a40,%eax
  731557:	85 c0                	test   %eax,%eax
  731559:	74 06                	je     0x731561
  73155b:	56                   	push   %esi
  73155c:	ff d0                	call   *%eax
  73155e:	83 c4 04             	add    $0x4,%esp
  731561:	5f                   	pop    %edi
  731562:	b8 01 00 00 00       	mov    $0x1,%eax
  731567:	89 46 08             	mov    %eax,0x8(%esi)
  73156a:	5e                   	pop    %esi
  73156b:	5b                   	pop    %ebx
  73156c:	5d                   	pop    %ebp
  73156d:	8b 4c 24 0c          	mov    0xc(%esp),%ecx
  731571:	64 89 0d 00 00 00 00 	mov    %ecx,%fs:0x0
  731578:	83 c4 18             	add    $0x18,%esp
  73157b:	c3                   	ret
  73157c:	3d 0b 41 03 80       	cmp    $0x8003410b,%eax
  731581:	0f 85 eb 00 00 00    	jne    0x731672
  731587:	8b 45 04             	mov    0x4(%ebp),%eax
  73158a:	8d 44 28 08          	lea    0x8(%eax,%ebp,1),%eax
  73158e:	83 c5 08             	add    $0x8,%ebp
  731591:	3b e8                	cmp    %eax,%ebp
  731593:	89 44 24 18          	mov    %eax,0x18(%esp)
  731597:	0f 83 bd 00 00 00    	jae    0x73165a
  73159d:	8d 49 00             	lea    0x0(%ecx),%ecx
  7315a0:	0f b6 4d 0c          	movzbl 0xc(%ebp),%ecx
  7315a4:	8d 5d 08             	lea    0x8(%ebp),%ebx
  7315a7:	33 c0                	xor    %eax,%eax
  7315a9:	85 c9                	test   %ecx,%ecx
  7315ab:	8d 73 08             	lea    0x8(%ebx),%esi
  7315ae:	76 0a                	jbe    0x7315ba
  7315b0:	8b d6                	mov    %esi,%edx
  7315b2:	40                   	inc    %eax
  7315b3:	83 c2 10             	add    $0x10,%edx
  7315b6:	3b c1                	cmp    %ecx,%eax
  7315b8:	72 f8                	jb     0x7315b2
  7315ba:	53                   	push   %ebx
  7315bb:	b9 c4 a4 9a 00       	mov    $0x9aa4c4,%ecx
  7315c0:	e8 7b f9 ff ff       	call   0x730f40
  7315c5:	89 18                	mov    %ebx,(%eax)
  7315c7:	8a 43 04             	mov    0x4(%ebx),%al
  7315ca:	84 c0                	test   %al,%al
  7315cc:	c7 44 24 2c 00 00 00 	movl   $0x0,0x2c(%esp)
  7315d3:	00 
  7315d4:	76 73                	jbe    0x731649
  7315d6:	8d 7e 04             	lea    0x4(%esi),%edi
  7315d9:	8d a4 24 00 00 00 00 	lea    0x0(%esp),%esp
  7315e0:	83 3f 00             	cmpl   $0x0,(%edi)
  7315e3:	74 4b                	je     0x731630
  7315e5:	8b 0d b4 5f 91 00    	mov    0x915fb4,%ecx
  7315eb:	51                   	push   %ecx
  7315ec:	e8 4f 4d d3 ff       	call   0x466340
  7315f1:	8b f0                	mov    %eax,%esi
  7315f3:	83 c4 04             	add    $0x4,%esp
  7315f6:	89 74 24 14          	mov    %esi,0x14(%esp)
  7315fa:	85 f6                	test   %esi,%esi
  7315fc:	c7 44 24 24 01 00 00 	movl   $0x1,0x24(%esp)
  731603:	00 
  731604:	74 1e                	je     0x731624
  731606:	8b 07                	mov    (%edi),%eax
  731608:	33 c9                	xor    %ecx,%ecx
  73160a:	89 4e 08             	mov    %ecx,0x8(%esi)
  73160d:	89 4e 0c             	mov    %ecx,0xc(%esi)
  731610:	50                   	push   %eax
  731611:	8b ce                	mov    %esi,%ecx
  731613:	e8 d8 54 dd ff       	call   0x506af0
  731618:	8b c6                	mov    %esi,%eax
  73161a:	c7 44 24 24 ff ff ff 	movl   $0xffffffff,0x24(%esp)
  731621:	ff 
  731622:	eb 0e                	jmp    0x731632
  731624:	33 c0                	xor    %eax,%eax
  731626:	c7 44 24 24 ff ff ff 	movl   $0xffffffff,0x24(%esp)
  73162d:	ff 
  73162e:	eb 02                	jmp    0x731632
  731630:	33 c0                	xor    %eax,%eax
  731632:	89 47 04             	mov    %eax,0x4(%edi)
  731635:	8b 44 24 2c          	mov    0x2c(%esp),%eax
  731639:	0f b6 53 04          	movzbl 0x4(%ebx),%edx
  73163d:	40                   	inc    %eax
  73163e:	83 c7 10             	add    $0x10,%edi
  731641:	3b c2                	cmp    %edx,%eax
  731643:	89 44 24 2c          	mov    %eax,0x2c(%esp)
  731647:	72 97                	jb     0x7315e0
  731649:	8b 45 04             	mov    0x4(%ebp),%eax
  73164c:	8d 6c 28 08          	lea    0x8(%eax,%ebp,1),%ebp
  731650:	3b 6c 24 18          	cmp    0x18(%esp),%ebp
  731654:	0f 82 46 ff ff ff    	jb     0x7315a0
  73165a:	5f                   	pop    %edi
  73165b:	5e                   	pop    %esi
  73165c:	5b                   	pop    %ebx
  73165d:	b8 01 00 00 00       	mov    $0x1,%eax
  731662:	5d                   	pop    %ebp
  731663:	8b 4c 24 0c          	mov    0xc(%esp),%ecx
  731667:	64 89 0d 00 00 00 00 	mov    %ecx,%fs:0x0
  73166e:	83 c4 18             	add    $0x18,%esp
  731671:	c3                   	ret
  731672:	3d 15 41 03 80       	cmp    $0x80034115,%eax
  731677:	0f 85 8d 00 00 00    	jne    0x73170a
  73167d:	8b 4d 04             	mov    0x4(%ebp),%ecx
  731680:	8d 4c 29 08          	lea    0x8(%ecx,%ebp,1),%ecx
  731684:	83 c5 08             	add    $0x8,%ebp
  731687:	3b e9                	cmp    %ecx,%ebp
  731689:	73 67                	jae    0x7316f2
  73168b:	eb 03                	jmp    0x731690
  73168d:	8d 49 00             	lea    0x0(%ecx),%ecx
  731690:	8b 45 00             	mov    0x0(%ebp),%eax
  731693:	3d 16 41 03 00       	cmp    $0x34116,%eax
  731698:	75 0b                	jne    0x7316a5
  73169a:	8d 55 08             	lea    0x8(%ebp),%edx
  73169d:	89 15 58 3a 9a 00    	mov    %edx,0x9a3a58
  7316a3:	eb 42                	jmp    0x7316e7
  7316a5:	3d 17 41 03 00       	cmp    $0x34117,%eax
  7316aa:	75 1b                	jne    0x7316c7
  7316ac:	8d 45 08             	lea    0x8(%ebp),%eax
  7316af:	a3 60 3a 9a 00       	mov    %eax,0x9a3a60
  7316b4:	8b 45 04             	mov    0x4(%ebp),%eax
  7316b7:	99                   	cltd
  7316b8:	83 e2 03             	and    $0x3,%edx
  7316bb:	03 c2                	add    %edx,%eax
  7316bd:	c1 f8 02             	sar    $0x2,%eax
  7316c0:	a3 5c 3a 9a 00       	mov    %eax,0x9a3a5c
  7316c5:	eb 20                	jmp    0x7316e7
  7316c7:	3d 18 41 03 00       	cmp    $0x34118,%eax
  7316cc:	75 19                	jne    0x7316e7
  7316ce:	8d 45 17             	lea    0x17(%ebp),%eax
  7316d1:	83 e0 f0             	and    $0xfffffff0,%eax
  7316d4:	8d 50 30             	lea    0x30(%eax),%edx
  7316d7:	89 50 28             	mov    %edx,0x28(%eax)
  7316da:	0f bf 50 26          	movswl 0x26(%eax),%edx
  7316de:	8b 35 60 3a 9a 00    	mov    0x9a3a60,%esi
  7316e4:	89 04 96             	mov    %eax,(%esi,%edx,4)
  7316e7:	8b 45 04             	mov    0x4(%ebp),%eax
  7316ea:	8d 6c 28 08          	lea    0x8(%eax,%ebp,1),%ebp
  7316ee:	3b e9                	cmp    %ecx,%ebp
  7316f0:	72 9e                	jb     0x731690
  7316f2:	5f                   	pop    %edi
  7316f3:	5e                   	pop    %esi
  7316f4:	5b                   	pop    %ebx
  7316f5:	b8 01 00 00 00       	mov    $0x1,%eax
  7316fa:	5d                   	pop    %ebp
  7316fb:	8b 4c 24 0c          	mov    0xc(%esp),%ecx
  7316ff:	64 89 0d 00 00 00 00 	mov    %ecx,%fs:0x0
  731706:	83 c4 18             	add    $0x18,%esp
  731709:	c3                   	ret
  73170a:	8b 4c 24 1c          	mov    0x1c(%esp),%ecx
  73170e:	5f                   	pop    %edi
  73170f:	5e                   	pop    %esi
  731710:	5b                   	pop    %ebx
  731711:	33 c0                	xor    %eax,%eax
  731713:	5d                   	pop    %ebp
  731714:	64 89 0d 00 00 00 00 	mov    %ecx,%fs:0x0
  73171b:	83 c4 18             	add    $0x18,%esp
  73171e:	c3                   	ret
  73171f:	cc                   	int3
  731720:	56                   	push   %esi
  731721:	8b f1                	mov    %ecx,%esi
  731723:	e8 98 9e ff ff       	call   0x72b5c0
  731728:	89 46 04             	mov    %eax,0x4(%esi)
  73172b:	c6 40 15 01          	movb   $0x1,0x15(%eax)
  73172f:	8b 46 04             	mov    0x4(%esi),%eax
  731732:	89 40 04             	mov    %eax,0x4(%eax)
  731735:	8b 46 04             	mov    0x4(%esi),%eax
  731738:	89 00                	mov    %eax,(%eax)
  73173a:	8b 46 04             	mov    0x4(%esi),%eax
  73173d:	89 40 08             	mov    %eax,0x8(%eax)
  731740:	c7 46 08 00 00 00 00 	movl   $0x0,0x8(%esi)
  731747:	8b c6                	mov    %esi,%eax
  731749:	5e                   	pop    %esi
  73174a:	c3                   	ret
  73174b:	cc                   	int3
  73174c:	cc                   	int3
  73174d:	cc                   	int3
  73174e:	cc                   	int3
  73174f:	cc                   	int3
  731750:	51                   	push   %ecx
  731751:	83 c8 ff             	or     $0xffffffff,%eax
  731754:	a3 b4 aa 9a 00       	mov    %eax,0x9aaab4
  731759:	a3 18 ab 9a 00       	mov    %eax,0x9aab18
  73175e:	a0 81 ac 9a 00       	mov    0x9aac81,%al
  731763:	84 c0                	test   %al,%al
  731765:	c6 05 80 ac 9a 00 01 	movb   $0x1,0x9aac80
  73176c:	75 29                	jne    0x731797
  73176e:	a1 08 b2 9a 00       	mov    0x9ab208,%eax
  731773:	85 c0                	test   %eax,%eax
  731775:	74 20                	je     0x731797
  731777:	8d 04 24             	lea    (%esp),%eax
  73177a:	50                   	push   %eax
  73177b:	b9 d0 a9 9a 00       	mov    $0x9aa9d0,%ecx
  731780:	e8 9b c7 ff ff       	call   0x72df20
  731785:	84 c0                	test   %al,%al
  731787:	74 0e                	je     0x731797
  731789:	8d 0c 24             	lea    (%esp),%ecx
  73178c:	51                   	push   %ecx
  73178d:	b9 d0 a9 9a 00       	mov    $0x9aa9d0,%ecx
  731792:	e8 c9 ec ff ff       	call   0x730460
  731797:	59                   	pop    %ecx
  731798:	c3                   	ret
  731799:	cc                   	int3
  73179a:	cc                   	int3
  73179b:	cc                   	int3
  73179c:	cc                   	int3
  73179d:	cc                   	int3
  73179e:	cc                   	int3
  73179f:	cc                   	int3
  7317a0:	51                   	push   %ecx
  7317a1:	83 c8 ff             	or     $0xffffffff,%eax
  7317a4:	56                   	push   %esi
  7317a5:	8b f1                	mov    %ecx,%esi
  7317a7:	c6 86 b0 02 00 00 01 	movb   $0x1,0x2b0(%esi)
  7317ae:	89 86 e4 00 00 00    	mov    %eax,0xe4(%esi)
  7317b4:	89 86 48 01 00 00    	mov    %eax,0x148(%esi)
  7317ba:	8a 86 b1 02 00 00    	mov    0x2b1(%esi),%al
  7317c0:	84 c0                	test   %al,%al
  7317c2:	75 24                	jne    0x7317e8
  7317c4:	8b 86 38 08 00 00    	mov    0x838(%esi),%eax
  7317ca:	85 c0                	test   %eax,%eax
  7317cc:	74 1a                	je     0x7317e8
  7317ce:	8d 44 24 04          	lea    0x4(%esp),%eax
  7317d2:	50                   	push   %eax
  7317d3:	e8 48 c7 ff ff       	call   0x72df20
  7317d8:	84 c0                	test   %al,%al
  7317da:	74 0c                	je     0x7317e8
  7317dc:	8d 4c 24 04          	lea    0x4(%esp),%ecx
  7317e0:	51                   	push   %ecx
  7317e1:	8b ce                	mov    %esi,%ecx
  7317e3:	e8 78 ec ff ff       	call   0x730460
  7317e8:	8b ce                	mov    %esi,%ecx
  7317ea:	e8 a1 eb ff ff       	call   0x730390
  7317ef:	5e                   	pop    %esi
  7317f0:	59                   	pop    %ecx
  7317f1:	c3                   	ret
  7317f2:	cc                   	int3
  7317f3:	cc                   	int3
  7317f4:	cc                   	int3
  7317f5:	cc                   	int3
  7317f6:	cc                   	int3
  7317f7:	cc                   	int3
  7317f8:	cc                   	int3
  7317f9:	cc                   	int3
  7317fa:	cc                   	int3
  7317fb:	cc                   	int3
  7317fc:	cc                   	int3
  7317fd:	cc                   	int3
  7317fe:	cc                   	int3
  7317ff:	cc                   	int3
  731800:	56                   	push   %esi
  731801:	8b f1                	mov    %ecx,%esi
  731803:	e8 b8 9d ff ff       	call   0x72b5c0
  731808:	89 46 04             	mov    %eax,0x4(%esi)
  73180b:	c6 40 15 01          	movb   $0x1,0x15(%eax)
  73180f:	8b 46 04             	mov    0x4(%esi),%eax
  731812:	89 40 04             	mov    %eax,0x4(%eax)
  731815:	8b 46 04             	mov    0x4(%esi),%eax
  731818:	89 00                	mov    %eax,(%eax)
  73181a:	8b 46 04             	mov    0x4(%esi),%eax
  73181d:	89 40 08             	mov    %eax,0x8(%eax)
  731820:	c7 46 08 00 00 00 00 	movl   $0x0,0x8(%esi)
  731827:	8b c6                	mov    %esi,%eax
  731829:	5e                   	pop    %esi
  73182a:	c3                   	ret
  73182b:	cc                   	int3
  73182c:	cc                   	int3
  73182d:	cc                   	int3
  73182e:	cc                   	int3
  73182f:	cc                   	int3
  731830:	51                   	push   %ecx
  731831:	56                   	push   %esi
  731832:	8b f1                	mov    %ecx,%esi
  731834:	8b 46 04             	mov    0x4(%esi),%eax
  731837:	8b 08                	mov    (%eax),%ecx
  731839:	57                   	push   %edi
  73183a:	50                   	push   %eax
  73183b:	51                   	push   %ecx
  73183c:	8d 44 24 10          	lea    0x10(%esp),%eax
  731840:	50                   	push   %eax
  731841:	8b ce                	mov    %esi,%ecx
  731843:	e8 68 ea ff ff       	call   0x7302b0
  731848:	8b 46 04             	mov    0x4(%esi),%eax
  73184b:	33 ff                	xor    %edi,%edi
  73184d:	3b c7                	cmp    %edi,%eax
  73184f:	74                   	.byte 0x74
