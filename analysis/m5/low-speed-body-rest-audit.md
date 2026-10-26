# Original body rest gate

Executable SHA256 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c. Static analysis, not original driving measurements.

Original post-collision body pass6bb770 calls primary slot40 and writes pooled state5d=1 only if returned byte is true. Constructor6b59f0 installs table8ac448; raw entry8ac488 resolves slot40 to699d60. Bounded export ghidra-sleep-gate/0x699d60.txt preserves assembly and pseudocode.

699d60 compares |linear velocity| + f32(|angular velocity|)*body bound norm against body attribute layout+f8, strictly less. It also requires signed pooled byte5c>2, returned through table8ac4a0 slot7c=671030. sleep-counter-accessor-assembly.txt retains the getter. This byte is not established to be wheel contact count; substituting four grounded wheels would be a guess.

Constructor6b59f0 computes pooled6c from the Euclidean norm of initialization bound vector+28, not inertia. Existing BMW collision bound provenance remains unchanged. Inherited racers rigidbodyspecs record590f0 layout119e0 has+f8=1 (checked raw values retained in rigidbody-rest-attributes.json), gravity+f0=-9.8128004. Existing native integration6978f0 supports the non-awake branch by clearing velocities without advancing pose, but the playable adapter never synthesizes native sleep/wake transitions.

Force interfaces697620/6977f0 and torque697680 wake the native body except disabled state2. Applying only699d60 speed threshold without native5c producer, collision pass and ordered wake semantics is incomplete and may incorrectly freeze a slope or suppress tire forces. No such threshold or arbitrary clamp was installed. Active post-wheel69d120 stop kernel is investigated separately in low-speed-tire-brake-audit.md. Its brake-hold and neutral-input branches must be measured separately.
