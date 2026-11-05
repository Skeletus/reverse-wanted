
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

004d9190 <.text+0xd8190>:
  4d9190:	56                   	push   %esi
  4d9191:	8b 71 24             	mov    0x24(%ecx),%esi
  4d9194:	85 f6                	test   %esi,%esi
  4d9196:	74 0e                	je     0x4d91a6
  4d9198:	8b 06                	mov    (%esi),%eax
  4d919a:	8b ce                	mov    %esi,%ecx
  4d919c:	ff 50 18             	call   *0x18(%eax)
  4d919f:	8b 76 04             	mov    0x4(%esi),%esi
  4d91a2:	85 f6                	test   %esi,%esi
  4d91a4:	75 f2                	jne    0x4d9198
  4d91a6:	5e                   	pop    %esi
  4d91a7:	c3                   	ret
  4d91a8:	cc                   	int3
  4d91a9:	cc                   	int3
  4d91aa:	cc                   	int3
  4d91ab:	cc                   	int3
  4d91ac:	cc                   	int3
  4d91ad:	cc                   	int3
  4d91ae:	cc                   	int3
  4d91af:	cc                   	int3
  4d91b0:	56                   	push   %esi
  4d91b1:	8b 71 24             	mov    0x24(%ecx),%esi
  4d91b4:	85 f6                	test   %esi,%esi
  4d91b6:	74 0e                	je     0x4d91c6
  4d91b8:	8b 06                	mov    (%esi),%eax
  4d91ba:	8b ce                	mov    %esi,%ecx
  4d91bc:	ff 50 28             	call   *0x28(%eax)
  4d91bf:	8b 76 04             	mov    0x4(%esi),%esi
  4d91c2:	85 f6                	test   %esi,%esi
  4d91c4:	75 f2                	jne    0x4d91b8
  4d91c6:	5e                   	pop    %esi
  4d91c7:	c3                   	ret
  4d91c8:	cc                   	int3
  4d91c9:	cc                   	int3
  4d91ca:	cc                   	int3
  4d91cb:	cc                   	int3
  4d91cc:	cc                   	int3
  4d91cd:	cc                   	int3
  4d91ce:	cc                   	int3
  4d91cf:	cc                   	int3
  4d91d0:	57                   	push   %edi
  4d91d1:	8b f9                	mov    %ecx,%edi
  4d91d3:	e8 d8 56 fd ff       	call   0x4ae8b0
  4d91d8:	84 c0                	test   %al,%al
  4d91da:	75 13                	jne    0x4d91ef
  4d91dc:	d9 44 24 08          	flds   0x8(%esp)
  4d91e0:	8b 44 24 08          	mov    0x8(%esp),%eax
  4d91e4:	d8 47 3c             	fadds  0x3c(%edi)
  4d91e7:	89 47 40             	mov    %eax,0x40(%edi)
  4d91ea:	d9 5f 3c             	fstps  0x3c(%edi)
  4d91ed:	eb 07                	jmp    0x4d91f6
  4d91ef:	c7 47 40 00 00 00 00 	movl   $0x0,0x40(%edi)
  4d91f6:	8a 47 38             	mov    0x38(%edi),%al
  4d91f9:	84 c0                	test   %al,%al
  4d91fb:	74 4b                	je     0x4d9248
  4d91fd:	53                   	push   %ebx
  4d91fe:	8b 5c 24 0c          	mov    0xc(%esp),%ebx
  4d9202:	56                   	push   %esi
  4d9203:	8b 77 20             	mov    0x20(%edi),%esi
  4d9206:	85 f6                	test   %esi,%esi
  4d9208:	74 1c                	je     0x4d9226
  4d920a:	8d 9b 00 00 00 00    	lea    0x0(%ebx),%ebx
  4d9210:	8b 16                	mov    (%esi),%edx
  4d9212:	53                   	push   %ebx
  4d9213:	8b ce                	mov    %esi,%ecx
  4d9215:	ff 52 24             	call   *0x24(%edx)
  4d9218:	8b 06                	mov    (%esi),%eax
  4d921a:	8b ce                	mov    %esi,%ecx
  4d921c:	ff 50 30             	call   *0x30(%eax)
  4d921f:	8b 76 04             	mov    0x4(%esi),%esi
  4d9222:	85 f6                	test   %esi,%esi
  4d9224:	75 ea                	jne    0x4d9210
  4d9226:	8b 77 24             	mov    0x24(%edi),%esi
  4d9229:	85 f6                	test   %esi,%esi
  4d922b:	74 19                	je     0x4d9246
  4d922d:	8d 49 00             	lea    0x0(%ecx),%ecx
  4d9230:	8b 16                	mov    (%esi),%edx
  4d9232:	53                   	push   %ebx
  4d9233:	8b ce                	mov    %esi,%ecx
  4d9235:	ff 52 24             	call   *0x24(%edx)
  4d9238:	8b 06                	mov    (%esi),%eax
  4d923a:	8b ce                	mov    %esi,%ecx
  4d923c:	ff 50 30             	call   *0x30(%eax)
  4d923f:	8b 76 04             	mov    0x4(%esi),%esi
  4d9242:	85 f6                	test   %esi,%esi
  4d9244:	75 ea                	jne    0x4d9230
  4d9246:	5e                   	pop    %esi
  4d9247:	5b                   	pop    %ebx
  4d9248:	5f                   	pop    %edi
  4d9249:	c2 04 00             	ret    $0x4
  4d924c:	cc                   	int3
  4d924d:	cc                   	int3
  4d924e:	cc                   	int3
  4d924f:	cc                   	int3
  4d9250:	53                   	push   %ebx
  4d9251:	56                   	push   %esi
  4d9252:	57                   	push   %edi
  4d9253:	8b f9                	mov    %ecx,%edi
  4d9255:	8b 4f 20             	mov    0x20(%edi),%ecx
  4d9258:	33 db                	xor    %ebx,%ebx
  4d925a:	3b cb                	cmp    %ebx,%ecx
  4d925c:	74 11                	je     0x4d926f
  4d925e:	8b ff                	mov    %edi,%edi
  4d9260:	8b 01                	mov    (%ecx),%eax
  4d9262:	8b 71 04             	mov    0x4(%ecx),%esi
  4d9265:	6a 01                	push   $0x1
  4d9267:	ff 10                	call   *(%eax)
  4d9269:	3b f3                	cmp    %ebx,%esi
  4d926b:	8b ce                	mov    %esi,%ecx
  4d926d:	75 f1                	jne    0x4d9260
  4d926f:	8b 4f 24             	mov    0x24(%edi),%ecx
  4d9272:	3b cb                	cmp    %ebx,%ecx
  4d9274:	74 0f                	je     0x4d9285
  4d9276:	8b 11                	mov    (%ecx),%edx
  4d9278:	8b 71 04             	mov    0x4(%ecx),%esi
  4d927b:	6a 01                	push   $0x1
  4d927d:	ff 12                	call   *(%edx)
  4d927f:	3b f3                	cmp    %ebx,%esi
  4d9281:	8b ce                	mov    %esi,%ecx
  4d9283:	75 f1                	jne    0x4d9276
  4d9285:	89 5f 20             	mov    %ebx,0x20(%edi)
  4d9288:	89 5f 24             	mov    %ebx,0x24(%edi)
  4d928b:	89 5f 2c             	mov    %ebx,0x2c(%edi)
  4d928e:	89 5f 30             	mov    %ebx,0x30(%edi)
  4d9291:	5f                   	pop    %edi
  4d9292:	5e                   	pop    %esi
  4d9293:	5b                   	pop    %ebx
  4d9294:	c3                   	ret
  4d9295:	cc                   	int3
  4d9296:	cc                   	int3
  4d9297:	cc                   	int3
  4d9298:	cc                   	int3
  4d9299:	cc                   	int3
  4d929a:	cc                   	int3
  4d929b:	cc                   	int3
  4d929c:	cc                   	int3
  4d929d:	cc                   	int3
  4d929e:	cc                   	int3
  4d929f:	cc                   	int3
  4d92a0:	8b 41 24             	mov    0x24(%ecx),%eax
  4d92a3:	85 c0                	test   %eax,%eax
  4d92a5:	74 1d                	je     0x4d92c4
  4d92a7:	8b 4c 24 04          	mov    0x4(%esp),%ecx
  4d92ab:	eb 03                	jmp    0x4d92b0
  4d92ad:	8d 49 00             	lea    0x0(%ecx),%ecx
  4d92b0:	8b 50 20             	mov    0x20(%eax),%edx
  4d92b3:	c1 fa 04             	sar    $0x4,%edx
  4d92b6:	83 e2 7f             	and    $0x7f,%edx
  4d92b9:	3b d1                	cmp    %ecx,%edx
  4d92bb:	74 09                	je     0x4d92c6
  4d92bd:	8b 40 04             	mov    0x4(%eax),%eax
  4d92c0:	85 c0                	test   %eax,%eax
  4d92c2:	75 ec                	jne    0x4d92b0
  4d92c4:	33 c0                	xor    %eax,%eax
  4d92c6:	c2 04 00             	ret    $0x4
  4d92c9:	cc                   	int3
  4d92ca:	cc                   	int3
  4d92cb:	cc                   	int3
  4d92cc:	cc                   	int3
  4d92cd:	cc                   	int3
  4d92ce:	cc                   	int3
  4d92cf:	cc                   	int3
  4d92d0:	8b 41 20             	mov    0x20(%ecx),%eax
  4d92d3:	85 c0                	test   %eax,%eax
  4d92d5:	74 1d                	je     0x4d92f4
  4d92d7:	8b 4c 24 04          	mov    0x4(%esp),%ecx
  4d92db:	eb 03                	jmp    0x4d92e0
  4d92dd:	8d 49 00             	lea    0x0(%ecx),%ecx
  4d92e0:	8b 50 20             	mov    0x20(%eax),%edx
  4d92e3:	c1 fa 04             	sar    $0x4,%edx
  4d92e6:	83 e2 7f             	and    $0x7f,%edx
  4d92e9:	3b d1                	cmp    %ecx,%edx
  4d92eb:	74 07                	je     0x4d92f4
  4d92ed:	8b 40 04             	mov    0x4(%eax),%eax
  4d92f0:	85 c0                	test   %eax,%eax
  4d92f2:	75 ec                	jne    0x4d92e0
  4d92f4:	c2 04 00             	ret    $0x4
  4d92f7:	cc                   	int3
  4d92f8:	cc                   	int3
  4d92f9:	cc                   	int3
  4d92fa:	cc                   	int3
  4d92fb:	cc                   	int3
  4d92fc:	cc                   	int3
  4d92fd:	cc                   	int3
  4d92fe:	cc                   	int3
  4d92ff:	cc                   	int3
  4d9300:	8b 44 24 04          	mov    0x4(%esp),%eax
  4d9304:	56                   	push   %esi
  4d9305:	57                   	push   %edi
  4d9306:	8b f9                	mov    %ecx,%edi
  4d9308:	8b 77 20             	mov    0x20(%edi),%esi
  4d930b:	85 f6                	test   %esi,%esi
  4d930d:	89 47 1c             	mov    %eax,0x1c(%edi)
  4d9310:	c6 47 38 01          	movb   $0x1,0x38(%edi)
  4d9314:	74 0e                	je     0x4d9324
  4d9316:	8b 16                	mov    (%esi),%edx
  4d9318:	8b ce                	mov    %esi,%ecx
  4d931a:	ff 52 1c             	call   *0x1c(%edx)
  4d931d:	8b 76 04             	mov    0x4(%esi),%esi
  4d9320:	85 f6                	test   %esi,%esi
  4d9322:	75 f2                	jne    0x4d9316
  4d9324:	8b 07                	mov    (%edi),%eax
  4d9326:	8b cf                	mov    %edi,%ecx
  4d9328:	ff 50 10             	call   *0x10(%eax)
  4d932b:	5f                   	pop    %edi
  4d932c:	5e                   	pop    %esi
  4d932d:	c2 04 00             	ret    $0x4
  4d9330:	b8 c4 f9 8e 00       	mov    $0x8ef9c4,%eax
  4d9335:	c3                   	ret
  4d9336:	cc                   	int3
  4d9337:	cc                   	int3
  4d9338:	cc                   	int3
  4d9339:	cc                   	int3
  4d933a:	cc                   	int3
  4d933b:	cc                   	int3
  4d933c:	cc                   	int3
  4d933d:	cc                   	int3
  4d933e:	cc                   	int3
  4d933f:	cc                   	int3
  4d9340:	a1 c8 f9 8e 00       	mov    0x8ef9c8,%eax
  4d9345:	c3                   	ret
  4d9346:	cc                   	int3
  4d9347:	cc                   	int3
  4d9348:	cc                   	int3
  4d9349:	cc                   	int3
  4d934a:	cc                   	int3
  4d934b:	cc                   	int3
  4d934c:	cc                   	int3
  4d934d:	cc                   	int3
  4d934e:	cc                   	int3
  4d934f:	cc                   	int3
  4d9350:	8b 44 24 04          	mov    0x4(%esp),%eax
  4d9354:	56                   	push   %esi
  4d9355:	57                   	push   %edi
  4d9356:	8b f9                	mov    %ecx,%edi
  4d9358:	8b 77 20             	mov    0x20(%edi),%esi
  4d935b:	85 f6                	test   %esi,%esi
  4d935d:	89 47 44             	mov    %eax,0x44(%edi)
  4d9360:	89 47 1c             	mov    %eax,0x1c(%edi)
  4d9363:	c6 47 38 01          	movb   $0x1,0x38(%edi)
  4d9367:	74 15                	je     0x4d937e
  4d9369:	8d a4 24 00 00 00 00 	lea    0x0(%esp),%esp
  4d9370:	8b 06                	mov    (%esi),%eax
  4d9372:	8b ce                	mov    %esi,%ecx
  4d9374:	ff 50 1c             	call   *0x1c(%eax)
  4d9377:	8b 76 04             	mov    0x4(%esi),%esi
  4d937a:	85 f6                	test   %esi,%esi
  4d937c:	75 f2                	jne    0x4d9370
  4d937e:	8b 17                	mov    (%edi),%edx
  4d9380:	8b cf                	mov    %edi,%ecx
  4d9382:	ff 52 10             	call   *0x10(%edx)
  4d9385:	5f                   	pop    %edi
  4d9386:	5e                   	pop    %esi
  4d9387:	c2 04 00             	ret    $0x4
  4d938a:	cc                   	int3
  4d938b:	cc                   	int3
  4d938c:	cc                   	int3
  4d938d:	cc                   	int3
  4d938e:	cc                   	int3
  4d938f:	cc                   	int3
  4d9390:	b8 d4 f9 8e 00       	mov    $0x8ef9d4,%eax
  4d9395:	c3                   	ret
  4d9396:	cc                   	int3
  4d9397:	cc                   	int3
  4d9398:	cc                   	int3
  4d9399:	cc                   	int3
  4d939a:	cc                   	int3
  4d939b:	cc                   	int3
  4d939c:	cc                   	int3
  4d939d:	cc                   	int3
  4d939e:	cc                   	int3
  4d939f:	cc                   	int3
  4d93a0:	a1 d8 f9 8e 00       	mov    0x8ef9d8,%eax
  4d93a5:	c3                   	ret
  4d93a6:	cc                   	int3
  4d93a7:	cc                   	int3
  4d93a8:	cc                   	int3
  4d93a9:	cc                   	int3
  4d93aa:	cc                   	int3
  4d93ab:	cc                   	int3
  4d93ac:	cc                   	int3
  4d93ad:	cc                   	int3
  4d93ae:	cc                   	int3
  4d93af:	cc                   	int3
  4d93b0:	b8 e4 f9 8e 00       	mov    $0x8ef9e4,%eax
  4d93b5:	c3                   	ret
  4d93b6:	cc                   	int3
  4d93b7:	cc                   	int3
  4d93b8:	cc                   	int3
  4d93b9:	cc                   	int3
  4d93ba:	cc                   	int3
  4d93bb:	cc                   	int3
  4d93bc:	cc                   	int3
  4d93bd:	cc                   	int3
  4d93be:	cc                   	int3
  4d93bf:	cc                   	int3
  4d93c0:	a1 e8 f9 8e 00       	mov    0x8ef9e8,%eax
  4d93c5:	c3                   	ret
  4d93c6:	cc                   	int3
  4d93c7:	cc                   	int3
  4d93c8:	cc                   	int3
  4d93c9:	cc                   	int3
  4d93ca:	cc                   	int3
  4d93cb:	cc                   	int3
  4d93cc:	cc                   	int3
  4d93cd:	cc                   	int3
  4d93ce:	cc                   	int3
  4d93cf:	cc                   	int3
  4d93d0:	8b c1                	mov    %ecx,%eax
  4d93d2:	8b 4c 24 04          	mov    0x4(%esp),%ecx
  4d93d6:	8b 11                	mov    (%ecx),%edx
  4d93d8:	89 10                	mov    %edx,(%eax)
  4d93da:	8b 51 04             	mov    0x4(%ecx),%edx
  4d93dd:	89 50 04             	mov    %edx,0x4(%eax)
  4d93e0:	8b 51 08             	mov    0x8(%ecx),%edx
  4d93e3:	89 50 08             	mov    %edx,0x8(%eax)
  4d93e6:	d9 41 14             	flds   0x14(%ecx)
  4d93e9:	d9 41 18             	flds   0x18(%ecx)
  4d93ec:	8b 51 10             	mov    0x10(%ecx),%edx
  4d93ef:	d9 c9                	fxch   %st(1)
  4d93f1:	89 50 10             	mov    %edx,0x10(%eax)
  4d93f4:	d9 58 14             	fstps  0x14(%eax)
  4d93f7:	d9 58 18             	fstps  0x18(%eax)
  4d93fa:	8b 49 20             	mov    0x20(%ecx),%ecx
  4d93fd:	89 48 20             	mov    %ecx,0x20(%eax)
  4d9400:	c2 04 00             	ret    $0x4
  4d9403:	cc                   	int3
  4d9404:	cc                   	int3
  4d9405:	cc                   	int3
  4d9406:	cc                   	int3
  4d9407:	cc                   	int3
  4d9408:	cc                   	int3
  4d9409:	cc                   	int3
  4d940a:	cc                   	int3
  4d940b:	cc                   	int3
  4d940c:	cc                   	int3
  4d940d:	cc                   	int3
  4d940e:	cc                   	int3
  4d940f:	cc                   	int3
  4d9410:	b8 f4 f9 8e 00       	mov    $0x8ef9f4,%eax
  4d9415:	c3                   	ret
  4d9416:	cc                   	int3
  4d9417:	cc                   	int3
  4d9418:	cc                   	int3
  4d9419:	cc                   	int3
  4d941a:	cc                   	int3
  4d941b:	cc                   	int3
  4d941c:	cc                   	int3
  4d941d:	cc                   	int3
  4d941e:	cc                   	int3
  4d941f:	cc                   	int3
  4d9420:	a1 f8 f9 8e 00       	mov    0x8ef9f8,%eax
  4d9425:	c3                   	ret
  4d9426:	cc                   	int3
  4d9427:	cc                   	int3
  4d9428:	cc                   	int3
  4d9429:	cc                   	int3
  4d942a:	cc                   	int3
  4d942b:	cc                   	int3
  4d942c:	cc                   	int3
  4d942d:	cc                   	int3
  4d942e:	cc                   	int3
  4d942f:	cc                   	int3
  4d9430:	b8 04 fa 8e 00       	mov    $0x8efa04,%eax
  4d9435:	c3                   	ret
  4d9436:	cc                   	int3
  4d9437:	cc                   	int3
  4d9438:	cc                   	int3
  4d9439:	cc                   	int3
  4d943a:	cc                   	int3
  4d943b:	cc                   	int3
  4d943c:	cc                   	int3
  4d943d:	cc                   	int3
  4d943e:	cc                   	int3
  4d943f:	cc                   	int3
