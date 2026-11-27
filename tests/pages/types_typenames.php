<?php
// t() unwrapped: each case catches its own throw
function a1(int|string $x) {} function a2(string|int $x) {} function a3(float|string $x) {} function a4(int|null $x) {}
function a5(null|int $x) {} function a6(int|string|null $x) {} function a7(bool|array $x) {} function a8(array|int $x) {}
function a9(float|int|string|bool|array|null $x) {} function a10(iterable $x) {} function a11(?iterable $x) {} function a12(iterable|int $x) {}
function a13(callable|int|null $x) {} function a14(stdClass|int $x) {} function a15(Countable|string|null $x) {} function a16(Traversable|array $x) {}
function a17(null|false $x) {} function a18(int|false $x) {} function a19(false|int $x) {} function a20(?float $x) {}
function a21(INT $x) {} function a22(\Countable $x) {} function a23(countable $x) {} function a24(object|null $x) {}
function a25(callable $x) {} function a26(STDCLASS|int $x) {} function a27(int|float|false|null $x) {} function a28(true|null $x) {}
echo "1: "; try { var_dump(a1([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(a2([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(a3([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(a4([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(a5([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { var_dump(a6([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { var_dump(a7(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { var_dump(a8(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "9: "; try { var_dump(a9(new stdClass)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { var_dump(a10(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "11: "; try { var_dump(a11(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "12: "; try { var_dump(a12("a")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "13: "; try { var_dump(a13([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "14: "; try { var_dump(a14("a")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { var_dump(a15([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "16: "; try { var_dump(a16(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "17: "; try { var_dump(a17(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "18: "; try { var_dump(a18(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "19: "; try { var_dump(a19(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "20: "; try { var_dump(a20([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "21: "; try { var_dump(a21([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "22: "; try { var_dump(a22(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "23: "; try { var_dump(a23(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "24: "; try { var_dump(a24(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "25: "; try { var_dump(a25(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "26: "; try { var_dump(a26("a")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "27: "; try { var_dump(a27([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "28: "; try { var_dump(a28(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
function a29(array|callable $x) {} function a30(string|object|array $x) {} function a31(callable|Countable $x) {} function a32(int|iterable|callable $x) {}
function a33(Countable|ArrayAccess|int $x) {} function a34(ArrayAccess|Countable $x) {} function a35(false|null|float $x) {} function a36(string|true $x) {}
echo "29: "; try { var_dump(a29(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "30: "; try { var_dump(a30(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "31: "; try { var_dump(a31(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "32: "; try { var_dump(a32("x")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "33: "; try { var_dump(a33("x")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "34: "; try { var_dump(a34(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "35: "; try { var_dump(a35([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "36: "; try { var_dump(a36([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
