<?php
// t() unwrapped: each case catches its own throw
function r1(): int { return "5"; } function r2(): int { return " 5 "; } function r3(): int { return 5.0; } function r4(): int { return true; }
function r5(): int { return "abc"; } function r6(): int { return null; } function r7(): int { } function r8(): int { return 1e20; }
function r9(): float { return 5; } function r10(): float { return "1e3"; } function r11(): string { return 5.0; } function r12(): string { return 0.1 + 0.2; }
function r13(): bool { return 0; } function r14(): bool { return "0.0"; } function r15(): ?int { return null; } function r16(): ?int { }
function r17(): mixed { } function r18(): mixed { return null; } function r19(): void { } function r20(): void { return; }
function r21(): int|string { return 5.0; } function r22(): int|float { return "5.5"; } function r23(): null { return null; } function r24(): false { return false; }
function r25(): false { return 0; } function r26(): true { return true; } function r27(): iterable { return [1]; } function r28(): iterable { return 1; }
function r29(): array { return "a"; } function r30(): ?string { return 5; } function r31(): int|false { return false; } function r32(): string { return []; }
echo "1: "; try { var_dump(r1()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(r2()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(r3()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(r4()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(r5()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { var_dump(r6()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { var_dump(r7()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { var_dump(r8()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "9: "; try { var_dump(r9()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { var_dump(r10()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "11: "; try { var_dump(r11()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "12: "; try { var_dump(r12()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "13: "; try { var_dump(r13()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "14: "; try { var_dump(r14()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { var_dump(r15()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "16: "; try { var_dump(r16()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "17: "; try { var_dump(r17()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "18: "; try { var_dump(r18()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "19: "; try { var_dump(r19()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "20: "; try { var_dump(r20()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "21: "; try { var_dump(r21()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "22: "; try { var_dump(r22()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "23: "; try { var_dump(r23()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "24: "; try { var_dump(r24()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "25: "; try { var_dump(r25()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "26: "; try { var_dump(r26()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "27: "; try { var_dump(r27()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "28: "; try { var_dump(r28()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "29: "; try { var_dump(r29()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "30: "; try { var_dump(r30()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "31: "; try { var_dump(r31()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "32: "; try { var_dump(r32()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
