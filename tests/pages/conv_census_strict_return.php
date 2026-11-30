<?php declare(strict_types=1);
function f0($x): null { return $x; }
function f1($x): int { return $x; }
function f2($x): null|int { return $x; }
function f3($x): float { return $x; }
function f4($x): null|float { return $x; }
function f5($x): float|int { return $x; }
function f6($x): null|float|int { return $x; }
function f7($x): string { return $x; }
function f8($x): null|string { return $x; }
function f9($x): string|int { return $x; }
function f10($x): null|string|int { return $x; }
function f11($x): string|float { return $x; }
function f12($x): null|string|float { return $x; }
function f13($x): string|float|int { return $x; }
function f14($x): null|string|float|int { return $x; }
function f15($x): bool { return $x; }
function f16($x): null|bool { return $x; }
function f17($x): bool|int { return $x; }
function f18($x): null|bool|int { return $x; }
function f19($x): bool|float { return $x; }
function f20($x): null|bool|float { return $x; }
function f21($x): bool|float|int { return $x; }
function f22($x): null|bool|float|int { return $x; }
function f23($x): bool|string { return $x; }
function f24($x): null|bool|string { return $x; }
function f25($x): bool|string|int { return $x; }
function f26($x): null|bool|string|int { return $x; }
function f27($x): bool|string|float { return $x; }
function f28($x): null|bool|string|float { return $x; }
function f29($x): bool|string|float|int { return $x; }
function f30($x): null|bool|string|float|int { return $x; }
function f31($x): false { return $x; }
function f32($x): null|false { return $x; }
function f33($x): false|int { return $x; }
function f34($x): null|false|int { return $x; }
function f35($x): false|float { return $x; }
function f36($x): null|false|float { return $x; }
function f37($x): false|float|int { return $x; }
function f38($x): null|false|float|int { return $x; }
function f39($x): false|string { return $x; }
function f40($x): null|false|string { return $x; }
function f41($x): false|string|int { return $x; }
function f42($x): null|false|string|int { return $x; }
function f43($x): false|string|float { return $x; }
function f44($x): null|false|string|float { return $x; }
function f45($x): false|string|float|int { return $x; }
function f46($x): null|false|string|float|int { return $x; }
function f47($x): true { return $x; }
function f48($x): null|true { return $x; }
function f49($x): true|int { return $x; }
function f50($x): null|true|int { return $x; }
function f51($x): true|float { return $x; }
function f52($x): null|true|float { return $x; }
function f53($x): true|float|int { return $x; }
function f54($x): null|true|float|int { return $x; }
function f55($x): true|string { return $x; }
function f56($x): null|true|string { return $x; }
function f57($x): true|string|int { return $x; }
function f58($x): null|true|string|int { return $x; }
function f59($x): true|string|float { return $x; }
function f60($x): null|true|string|float { return $x; }
function f61($x): true|string|float|int { return $x; }
function f62($x): null|true|string|float|int { return $x; }
function f63($x): mixed { return $x; }
function f64($x): array { return $x; }
function f65($x): ?array { return $x; }
function f66($x): iterable { return $x; }
function f67($x): object { return $x; }
function f68($x): ?int { return $x; }
function f69($x): ?string { return $x; }
function f70($x): ?bool { return $x; }
echo "0 0: "; try { var_dump(f0(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 1: "; try { var_dump(f0(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 2: "; try { var_dump(f0(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 3: "; try { var_dump(f0(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 4: "; try { var_dump(f0(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 5: "; try { var_dump(f0(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 6: "; try { var_dump(f0(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 7: "; try { var_dump(f0(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 8: "; try { var_dump(f0(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 9: "; try { var_dump(f0(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 10: "; try { var_dump(f0(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 11: "; try { var_dump(f0(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 12: "; try { var_dump(f0(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 13: "; try { var_dump(f0(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 14: "; try { var_dump(f0(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 15: "; try { var_dump(f0(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 16: "; try { var_dump(f0(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 17: "; try { var_dump(f0(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 18: "; try { var_dump(f0(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 19: "; try { var_dump(f0(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 20: "; try { var_dump(f0(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 21: "; try { var_dump(f0(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 22: "; try { var_dump(f0(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 23: "; try { var_dump(f0(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 24: "; try { var_dump(f0(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 25: "; try { var_dump(f0(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 26: "; try { var_dump(f0(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 27: "; try { var_dump(f0(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 28: "; try { var_dump(f0(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 29: "; try { var_dump(f0(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 30: "; try { var_dump(f0("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 31: "; try { var_dump(f0("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 32: "; try { var_dump(f0("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 33: "; try { var_dump(f0("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 34: "; try { var_dump(f0(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 35: "; try { var_dump(f0("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 36: "; try { var_dump(f0("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 37: "; try { var_dump(f0("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 38: "; try { var_dump(f0("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 39: "; try { var_dump(f0("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 40: "; try { var_dump(f0("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 41: "; try { var_dump(f0("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 42: "; try { var_dump(f0(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 43: "; try { var_dump(f0("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 44: "; try { var_dump(f0("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 45: "; try { var_dump(f0("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 46: "; try { var_dump(f0("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 47: "; try { var_dump(f0("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 48: "; try { var_dump(f0(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 49: "; try { var_dump(f0("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 50: "; try { var_dump(f0("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 51: "; try { var_dump(f0("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 52: "; try { var_dump(f0("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 53: "; try { var_dump(f0("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 54: "; try { var_dump(f0("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 55: "; try { var_dump(f0("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 56: "; try { var_dump(f0("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 57: "; try { var_dump(f0("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 58: "; try { var_dump(f0("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 59: "; try { var_dump(f0("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 60: "; try { var_dump(f0("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 61: "; try { var_dump(f0("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 62: "; try { var_dump(f0(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 63: "; try { var_dump(f0("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 64: "; try { var_dump(f0("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 65: "; try { var_dump(f0("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 66: "; try { var_dump(f0(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 67: "; try { var_dump(f0("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 68: "; try { var_dump(f0("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 69: "; try { var_dump(f0(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 70: "; try { var_dump(f0("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 71: "; try { var_dump(f0("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 72: "; try { var_dump(f0("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 73: "; try { var_dump(f0("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 74: "; try { var_dump(f0("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 75: "; try { var_dump(f0("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 76: "; try { var_dump(f0("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 77: "; try { var_dump(f0("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 78: "; try { var_dump(f0(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 79: "; try { var_dump(f0(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 80: "; try { var_dump(f0(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 81: "; try { var_dump(f0([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 82: "; try { var_dump(f0([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "0 83: "; try { var_dump(f0(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 0: "; try { var_dump(f1(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 1: "; try { var_dump(f1(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 2: "; try { var_dump(f1(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 3: "; try { var_dump(f1(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 4: "; try { var_dump(f1(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 5: "; try { var_dump(f1(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 6: "; try { var_dump(f1(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 7: "; try { var_dump(f1(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 8: "; try { var_dump(f1(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 9: "; try { var_dump(f1(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 10: "; try { var_dump(f1(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 11: "; try { var_dump(f1(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 12: "; try { var_dump(f1(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 13: "; try { var_dump(f1(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 14: "; try { var_dump(f1(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 15: "; try { var_dump(f1(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 16: "; try { var_dump(f1(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 17: "; try { var_dump(f1(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 18: "; try { var_dump(f1(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 19: "; try { var_dump(f1(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 20: "; try { var_dump(f1(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 21: "; try { var_dump(f1(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 22: "; try { var_dump(f1(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 23: "; try { var_dump(f1(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 24: "; try { var_dump(f1(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 25: "; try { var_dump(f1(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 26: "; try { var_dump(f1(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 27: "; try { var_dump(f1(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 28: "; try { var_dump(f1(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 29: "; try { var_dump(f1(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 30: "; try { var_dump(f1("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 31: "; try { var_dump(f1("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 32: "; try { var_dump(f1("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 33: "; try { var_dump(f1("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 34: "; try { var_dump(f1(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 35: "; try { var_dump(f1("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 36: "; try { var_dump(f1("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 37: "; try { var_dump(f1("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 38: "; try { var_dump(f1("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 39: "; try { var_dump(f1("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 40: "; try { var_dump(f1("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 41: "; try { var_dump(f1("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 42: "; try { var_dump(f1(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 43: "; try { var_dump(f1("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 44: "; try { var_dump(f1("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 45: "; try { var_dump(f1("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 46: "; try { var_dump(f1("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 47: "; try { var_dump(f1("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 48: "; try { var_dump(f1(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 49: "; try { var_dump(f1("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 50: "; try { var_dump(f1("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 51: "; try { var_dump(f1("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 52: "; try { var_dump(f1("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 53: "; try { var_dump(f1("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 54: "; try { var_dump(f1("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 55: "; try { var_dump(f1("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 56: "; try { var_dump(f1("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 57: "; try { var_dump(f1("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 58: "; try { var_dump(f1("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 59: "; try { var_dump(f1("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 60: "; try { var_dump(f1("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 61: "; try { var_dump(f1("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 62: "; try { var_dump(f1(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 63: "; try { var_dump(f1("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 64: "; try { var_dump(f1("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 65: "; try { var_dump(f1("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 66: "; try { var_dump(f1(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 67: "; try { var_dump(f1("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 68: "; try { var_dump(f1("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 69: "; try { var_dump(f1(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 70: "; try { var_dump(f1("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 71: "; try { var_dump(f1("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 72: "; try { var_dump(f1("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 73: "; try { var_dump(f1("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 74: "; try { var_dump(f1("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 75: "; try { var_dump(f1("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 76: "; try { var_dump(f1("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 77: "; try { var_dump(f1("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 78: "; try { var_dump(f1(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 79: "; try { var_dump(f1(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 80: "; try { var_dump(f1(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 81: "; try { var_dump(f1([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 82: "; try { var_dump(f1([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "1 83: "; try { var_dump(f1(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 0: "; try { var_dump(f2(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 1: "; try { var_dump(f2(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 2: "; try { var_dump(f2(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 3: "; try { var_dump(f2(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 4: "; try { var_dump(f2(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 5: "; try { var_dump(f2(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 6: "; try { var_dump(f2(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 7: "; try { var_dump(f2(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 8: "; try { var_dump(f2(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 9: "; try { var_dump(f2(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 10: "; try { var_dump(f2(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 11: "; try { var_dump(f2(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 12: "; try { var_dump(f2(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 13: "; try { var_dump(f2(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 14: "; try { var_dump(f2(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 15: "; try { var_dump(f2(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 16: "; try { var_dump(f2(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 17: "; try { var_dump(f2(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 18: "; try { var_dump(f2(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 19: "; try { var_dump(f2(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 20: "; try { var_dump(f2(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 21: "; try { var_dump(f2(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 22: "; try { var_dump(f2(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 23: "; try { var_dump(f2(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 24: "; try { var_dump(f2(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 25: "; try { var_dump(f2(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 26: "; try { var_dump(f2(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 27: "; try { var_dump(f2(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 28: "; try { var_dump(f2(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 29: "; try { var_dump(f2(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 30: "; try { var_dump(f2("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 31: "; try { var_dump(f2("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 32: "; try { var_dump(f2("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 33: "; try { var_dump(f2("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 34: "; try { var_dump(f2(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 35: "; try { var_dump(f2("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 36: "; try { var_dump(f2("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 37: "; try { var_dump(f2("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 38: "; try { var_dump(f2("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 39: "; try { var_dump(f2("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 40: "; try { var_dump(f2("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 41: "; try { var_dump(f2("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 42: "; try { var_dump(f2(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 43: "; try { var_dump(f2("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 44: "; try { var_dump(f2("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 45: "; try { var_dump(f2("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 46: "; try { var_dump(f2("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 47: "; try { var_dump(f2("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 48: "; try { var_dump(f2(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 49: "; try { var_dump(f2("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 50: "; try { var_dump(f2("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 51: "; try { var_dump(f2("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 52: "; try { var_dump(f2("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 53: "; try { var_dump(f2("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 54: "; try { var_dump(f2("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 55: "; try { var_dump(f2("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 56: "; try { var_dump(f2("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 57: "; try { var_dump(f2("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 58: "; try { var_dump(f2("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 59: "; try { var_dump(f2("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 60: "; try { var_dump(f2("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 61: "; try { var_dump(f2("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 62: "; try { var_dump(f2(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 63: "; try { var_dump(f2("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 64: "; try { var_dump(f2("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 65: "; try { var_dump(f2("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 66: "; try { var_dump(f2(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 67: "; try { var_dump(f2("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 68: "; try { var_dump(f2("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 69: "; try { var_dump(f2(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 70: "; try { var_dump(f2("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 71: "; try { var_dump(f2("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 72: "; try { var_dump(f2("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 73: "; try { var_dump(f2("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 74: "; try { var_dump(f2("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 75: "; try { var_dump(f2("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 76: "; try { var_dump(f2("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 77: "; try { var_dump(f2("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 78: "; try { var_dump(f2(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 79: "; try { var_dump(f2(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 80: "; try { var_dump(f2(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 81: "; try { var_dump(f2([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 82: "; try { var_dump(f2([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2 83: "; try { var_dump(f2(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 0: "; try { var_dump(f3(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 1: "; try { var_dump(f3(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 2: "; try { var_dump(f3(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 3: "; try { var_dump(f3(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 4: "; try { var_dump(f3(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 5: "; try { var_dump(f3(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 6: "; try { var_dump(f3(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 7: "; try { var_dump(f3(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 8: "; try { var_dump(f3(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 9: "; try { var_dump(f3(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 10: "; try { var_dump(f3(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 11: "; try { var_dump(f3(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 12: "; try { var_dump(f3(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 13: "; try { var_dump(f3(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 14: "; try { var_dump(f3(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 15: "; try { var_dump(f3(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 16: "; try { var_dump(f3(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 17: "; try { var_dump(f3(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 18: "; try { var_dump(f3(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 19: "; try { var_dump(f3(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 20: "; try { var_dump(f3(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 21: "; try { var_dump(f3(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 22: "; try { var_dump(f3(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 23: "; try { var_dump(f3(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 24: "; try { var_dump(f3(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 25: "; try { var_dump(f3(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 26: "; try { var_dump(f3(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 27: "; try { var_dump(f3(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 28: "; try { var_dump(f3(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 29: "; try { var_dump(f3(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 30: "; try { var_dump(f3("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 31: "; try { var_dump(f3("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 32: "; try { var_dump(f3("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 33: "; try { var_dump(f3("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 34: "; try { var_dump(f3(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 35: "; try { var_dump(f3("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 36: "; try { var_dump(f3("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 37: "; try { var_dump(f3("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 38: "; try { var_dump(f3("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 39: "; try { var_dump(f3("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 40: "; try { var_dump(f3("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 41: "; try { var_dump(f3("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 42: "; try { var_dump(f3(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 43: "; try { var_dump(f3("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 44: "; try { var_dump(f3("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 45: "; try { var_dump(f3("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 46: "; try { var_dump(f3("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 47: "; try { var_dump(f3("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 48: "; try { var_dump(f3(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 49: "; try { var_dump(f3("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 50: "; try { var_dump(f3("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 51: "; try { var_dump(f3("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 52: "; try { var_dump(f3("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 53: "; try { var_dump(f3("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 54: "; try { var_dump(f3("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 55: "; try { var_dump(f3("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 56: "; try { var_dump(f3("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 57: "; try { var_dump(f3("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 58: "; try { var_dump(f3("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 59: "; try { var_dump(f3("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 60: "; try { var_dump(f3("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 61: "; try { var_dump(f3("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 62: "; try { var_dump(f3(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 63: "; try { var_dump(f3("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 64: "; try { var_dump(f3("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 65: "; try { var_dump(f3("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 66: "; try { var_dump(f3(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 67: "; try { var_dump(f3("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 68: "; try { var_dump(f3("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 69: "; try { var_dump(f3(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 70: "; try { var_dump(f3("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 71: "; try { var_dump(f3("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 72: "; try { var_dump(f3("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 73: "; try { var_dump(f3("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 74: "; try { var_dump(f3("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 75: "; try { var_dump(f3("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 76: "; try { var_dump(f3("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 77: "; try { var_dump(f3("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 78: "; try { var_dump(f3(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 79: "; try { var_dump(f3(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 80: "; try { var_dump(f3(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 81: "; try { var_dump(f3([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 82: "; try { var_dump(f3([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3 83: "; try { var_dump(f3(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 0: "; try { var_dump(f4(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 1: "; try { var_dump(f4(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 2: "; try { var_dump(f4(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 3: "; try { var_dump(f4(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 4: "; try { var_dump(f4(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 5: "; try { var_dump(f4(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 6: "; try { var_dump(f4(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 7: "; try { var_dump(f4(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 8: "; try { var_dump(f4(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 9: "; try { var_dump(f4(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 10: "; try { var_dump(f4(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 11: "; try { var_dump(f4(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 12: "; try { var_dump(f4(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 13: "; try { var_dump(f4(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 14: "; try { var_dump(f4(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 15: "; try { var_dump(f4(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 16: "; try { var_dump(f4(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 17: "; try { var_dump(f4(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 18: "; try { var_dump(f4(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 19: "; try { var_dump(f4(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 20: "; try { var_dump(f4(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 21: "; try { var_dump(f4(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 22: "; try { var_dump(f4(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 23: "; try { var_dump(f4(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 24: "; try { var_dump(f4(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 25: "; try { var_dump(f4(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 26: "; try { var_dump(f4(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 27: "; try { var_dump(f4(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 28: "; try { var_dump(f4(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 29: "; try { var_dump(f4(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 30: "; try { var_dump(f4("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 31: "; try { var_dump(f4("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 32: "; try { var_dump(f4("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 33: "; try { var_dump(f4("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 34: "; try { var_dump(f4(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 35: "; try { var_dump(f4("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 36: "; try { var_dump(f4("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 37: "; try { var_dump(f4("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 38: "; try { var_dump(f4("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 39: "; try { var_dump(f4("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 40: "; try { var_dump(f4("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 41: "; try { var_dump(f4("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 42: "; try { var_dump(f4(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 43: "; try { var_dump(f4("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 44: "; try { var_dump(f4("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 45: "; try { var_dump(f4("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 46: "; try { var_dump(f4("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 47: "; try { var_dump(f4("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 48: "; try { var_dump(f4(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 49: "; try { var_dump(f4("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 50: "; try { var_dump(f4("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 51: "; try { var_dump(f4("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 52: "; try { var_dump(f4("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 53: "; try { var_dump(f4("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 54: "; try { var_dump(f4("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 55: "; try { var_dump(f4("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 56: "; try { var_dump(f4("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 57: "; try { var_dump(f4("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 58: "; try { var_dump(f4("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 59: "; try { var_dump(f4("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 60: "; try { var_dump(f4("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 61: "; try { var_dump(f4("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 62: "; try { var_dump(f4(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 63: "; try { var_dump(f4("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 64: "; try { var_dump(f4("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 65: "; try { var_dump(f4("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 66: "; try { var_dump(f4(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 67: "; try { var_dump(f4("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 68: "; try { var_dump(f4("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 69: "; try { var_dump(f4(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 70: "; try { var_dump(f4("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 71: "; try { var_dump(f4("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 72: "; try { var_dump(f4("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 73: "; try { var_dump(f4("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 74: "; try { var_dump(f4("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 75: "; try { var_dump(f4("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 76: "; try { var_dump(f4("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 77: "; try { var_dump(f4("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 78: "; try { var_dump(f4(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 79: "; try { var_dump(f4(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 80: "; try { var_dump(f4(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 81: "; try { var_dump(f4([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 82: "; try { var_dump(f4([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4 83: "; try { var_dump(f4(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 0: "; try { var_dump(f5(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 1: "; try { var_dump(f5(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 2: "; try { var_dump(f5(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 3: "; try { var_dump(f5(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 4: "; try { var_dump(f5(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 5: "; try { var_dump(f5(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 6: "; try { var_dump(f5(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 7: "; try { var_dump(f5(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 8: "; try { var_dump(f5(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 9: "; try { var_dump(f5(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 10: "; try { var_dump(f5(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 11: "; try { var_dump(f5(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 12: "; try { var_dump(f5(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 13: "; try { var_dump(f5(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 14: "; try { var_dump(f5(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 15: "; try { var_dump(f5(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 16: "; try { var_dump(f5(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 17: "; try { var_dump(f5(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 18: "; try { var_dump(f5(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 19: "; try { var_dump(f5(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 20: "; try { var_dump(f5(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 21: "; try { var_dump(f5(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 22: "; try { var_dump(f5(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 23: "; try { var_dump(f5(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 24: "; try { var_dump(f5(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 25: "; try { var_dump(f5(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 26: "; try { var_dump(f5(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 27: "; try { var_dump(f5(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 28: "; try { var_dump(f5(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 29: "; try { var_dump(f5(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 30: "; try { var_dump(f5("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 31: "; try { var_dump(f5("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 32: "; try { var_dump(f5("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 33: "; try { var_dump(f5("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 34: "; try { var_dump(f5(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 35: "; try { var_dump(f5("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 36: "; try { var_dump(f5("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 37: "; try { var_dump(f5("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 38: "; try { var_dump(f5("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 39: "; try { var_dump(f5("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 40: "; try { var_dump(f5("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 41: "; try { var_dump(f5("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 42: "; try { var_dump(f5(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 43: "; try { var_dump(f5("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 44: "; try { var_dump(f5("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 45: "; try { var_dump(f5("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 46: "; try { var_dump(f5("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 47: "; try { var_dump(f5("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 48: "; try { var_dump(f5(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 49: "; try { var_dump(f5("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 50: "; try { var_dump(f5("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 51: "; try { var_dump(f5("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 52: "; try { var_dump(f5("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 53: "; try { var_dump(f5("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 54: "; try { var_dump(f5("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 55: "; try { var_dump(f5("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 56: "; try { var_dump(f5("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 57: "; try { var_dump(f5("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 58: "; try { var_dump(f5("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 59: "; try { var_dump(f5("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 60: "; try { var_dump(f5("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 61: "; try { var_dump(f5("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 62: "; try { var_dump(f5(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 63: "; try { var_dump(f5("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 64: "; try { var_dump(f5("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 65: "; try { var_dump(f5("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 66: "; try { var_dump(f5(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 67: "; try { var_dump(f5("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 68: "; try { var_dump(f5("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 69: "; try { var_dump(f5(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 70: "; try { var_dump(f5("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 71: "; try { var_dump(f5("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 72: "; try { var_dump(f5("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 73: "; try { var_dump(f5("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 74: "; try { var_dump(f5("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 75: "; try { var_dump(f5("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 76: "; try { var_dump(f5("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 77: "; try { var_dump(f5("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 78: "; try { var_dump(f5(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 79: "; try { var_dump(f5(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 80: "; try { var_dump(f5(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 81: "; try { var_dump(f5([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 82: "; try { var_dump(f5([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5 83: "; try { var_dump(f5(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 0: "; try { var_dump(f6(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 1: "; try { var_dump(f6(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 2: "; try { var_dump(f6(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 3: "; try { var_dump(f6(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 4: "; try { var_dump(f6(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 5: "; try { var_dump(f6(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 6: "; try { var_dump(f6(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 7: "; try { var_dump(f6(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 8: "; try { var_dump(f6(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 9: "; try { var_dump(f6(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 10: "; try { var_dump(f6(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 11: "; try { var_dump(f6(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 12: "; try { var_dump(f6(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 13: "; try { var_dump(f6(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 14: "; try { var_dump(f6(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 15: "; try { var_dump(f6(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 16: "; try { var_dump(f6(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 17: "; try { var_dump(f6(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 18: "; try { var_dump(f6(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 19: "; try { var_dump(f6(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 20: "; try { var_dump(f6(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 21: "; try { var_dump(f6(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 22: "; try { var_dump(f6(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 23: "; try { var_dump(f6(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 24: "; try { var_dump(f6(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 25: "; try { var_dump(f6(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 26: "; try { var_dump(f6(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 27: "; try { var_dump(f6(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 28: "; try { var_dump(f6(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 29: "; try { var_dump(f6(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 30: "; try { var_dump(f6("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 31: "; try { var_dump(f6("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 32: "; try { var_dump(f6("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 33: "; try { var_dump(f6("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 34: "; try { var_dump(f6(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 35: "; try { var_dump(f6("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 36: "; try { var_dump(f6("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 37: "; try { var_dump(f6("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 38: "; try { var_dump(f6("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 39: "; try { var_dump(f6("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 40: "; try { var_dump(f6("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 41: "; try { var_dump(f6("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 42: "; try { var_dump(f6(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 43: "; try { var_dump(f6("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 44: "; try { var_dump(f6("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 45: "; try { var_dump(f6("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 46: "; try { var_dump(f6("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 47: "; try { var_dump(f6("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 48: "; try { var_dump(f6(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 49: "; try { var_dump(f6("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 50: "; try { var_dump(f6("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 51: "; try { var_dump(f6("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 52: "; try { var_dump(f6("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 53: "; try { var_dump(f6("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 54: "; try { var_dump(f6("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 55: "; try { var_dump(f6("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 56: "; try { var_dump(f6("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 57: "; try { var_dump(f6("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 58: "; try { var_dump(f6("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 59: "; try { var_dump(f6("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 60: "; try { var_dump(f6("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 61: "; try { var_dump(f6("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 62: "; try { var_dump(f6(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 63: "; try { var_dump(f6("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 64: "; try { var_dump(f6("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 65: "; try { var_dump(f6("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 66: "; try { var_dump(f6(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 67: "; try { var_dump(f6("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 68: "; try { var_dump(f6("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 69: "; try { var_dump(f6(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 70: "; try { var_dump(f6("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 71: "; try { var_dump(f6("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 72: "; try { var_dump(f6("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 73: "; try { var_dump(f6("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 74: "; try { var_dump(f6("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 75: "; try { var_dump(f6("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 76: "; try { var_dump(f6("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 77: "; try { var_dump(f6("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 78: "; try { var_dump(f6(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 79: "; try { var_dump(f6(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 80: "; try { var_dump(f6(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 81: "; try { var_dump(f6([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 82: "; try { var_dump(f6([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6 83: "; try { var_dump(f6(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 0: "; try { var_dump(f7(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 1: "; try { var_dump(f7(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 2: "; try { var_dump(f7(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 3: "; try { var_dump(f7(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 4: "; try { var_dump(f7(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 5: "; try { var_dump(f7(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 6: "; try { var_dump(f7(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 7: "; try { var_dump(f7(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 8: "; try { var_dump(f7(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 9: "; try { var_dump(f7(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 10: "; try { var_dump(f7(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 11: "; try { var_dump(f7(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 12: "; try { var_dump(f7(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 13: "; try { var_dump(f7(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 14: "; try { var_dump(f7(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 15: "; try { var_dump(f7(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 16: "; try { var_dump(f7(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 17: "; try { var_dump(f7(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 18: "; try { var_dump(f7(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 19: "; try { var_dump(f7(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 20: "; try { var_dump(f7(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 21: "; try { var_dump(f7(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 22: "; try { var_dump(f7(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 23: "; try { var_dump(f7(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 24: "; try { var_dump(f7(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 25: "; try { var_dump(f7(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 26: "; try { var_dump(f7(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 27: "; try { var_dump(f7(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 28: "; try { var_dump(f7(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 29: "; try { var_dump(f7(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 30: "; try { var_dump(f7("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 31: "; try { var_dump(f7("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 32: "; try { var_dump(f7("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 33: "; try { var_dump(f7("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 34: "; try { var_dump(f7(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 35: "; try { var_dump(f7("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 36: "; try { var_dump(f7("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 37: "; try { var_dump(f7("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 38: "; try { var_dump(f7("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 39: "; try { var_dump(f7("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 40: "; try { var_dump(f7("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 41: "; try { var_dump(f7("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 42: "; try { var_dump(f7(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 43: "; try { var_dump(f7("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 44: "; try { var_dump(f7("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 45: "; try { var_dump(f7("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 46: "; try { var_dump(f7("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 47: "; try { var_dump(f7("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 48: "; try { var_dump(f7(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 49: "; try { var_dump(f7("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 50: "; try { var_dump(f7("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 51: "; try { var_dump(f7("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 52: "; try { var_dump(f7("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 53: "; try { var_dump(f7("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 54: "; try { var_dump(f7("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 55: "; try { var_dump(f7("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 56: "; try { var_dump(f7("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 57: "; try { var_dump(f7("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 58: "; try { var_dump(f7("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 59: "; try { var_dump(f7("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 60: "; try { var_dump(f7("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 61: "; try { var_dump(f7("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 62: "; try { var_dump(f7(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 63: "; try { var_dump(f7("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 64: "; try { var_dump(f7("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 65: "; try { var_dump(f7("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 66: "; try { var_dump(f7(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 67: "; try { var_dump(f7("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 68: "; try { var_dump(f7("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 69: "; try { var_dump(f7(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 70: "; try { var_dump(f7("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 71: "; try { var_dump(f7("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 72: "; try { var_dump(f7("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 73: "; try { var_dump(f7("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 74: "; try { var_dump(f7("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 75: "; try { var_dump(f7("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 76: "; try { var_dump(f7("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 77: "; try { var_dump(f7("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 78: "; try { var_dump(f7(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 79: "; try { var_dump(f7(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 80: "; try { var_dump(f7(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 81: "; try { var_dump(f7([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 82: "; try { var_dump(f7([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7 83: "; try { var_dump(f7(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 0: "; try { var_dump(f8(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 1: "; try { var_dump(f8(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 2: "; try { var_dump(f8(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 3: "; try { var_dump(f8(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 4: "; try { var_dump(f8(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 5: "; try { var_dump(f8(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 6: "; try { var_dump(f8(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 7: "; try { var_dump(f8(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 8: "; try { var_dump(f8(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 9: "; try { var_dump(f8(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 10: "; try { var_dump(f8(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 11: "; try { var_dump(f8(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 12: "; try { var_dump(f8(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 13: "; try { var_dump(f8(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 14: "; try { var_dump(f8(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 15: "; try { var_dump(f8(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 16: "; try { var_dump(f8(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 17: "; try { var_dump(f8(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 18: "; try { var_dump(f8(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 19: "; try { var_dump(f8(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 20: "; try { var_dump(f8(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 21: "; try { var_dump(f8(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 22: "; try { var_dump(f8(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 23: "; try { var_dump(f8(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 24: "; try { var_dump(f8(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 25: "; try { var_dump(f8(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 26: "; try { var_dump(f8(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 27: "; try { var_dump(f8(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 28: "; try { var_dump(f8(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 29: "; try { var_dump(f8(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 30: "; try { var_dump(f8("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 31: "; try { var_dump(f8("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 32: "; try { var_dump(f8("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 33: "; try { var_dump(f8("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 34: "; try { var_dump(f8(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 35: "; try { var_dump(f8("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 36: "; try { var_dump(f8("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 37: "; try { var_dump(f8("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 38: "; try { var_dump(f8("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 39: "; try { var_dump(f8("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 40: "; try { var_dump(f8("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 41: "; try { var_dump(f8("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 42: "; try { var_dump(f8(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 43: "; try { var_dump(f8("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 44: "; try { var_dump(f8("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 45: "; try { var_dump(f8("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 46: "; try { var_dump(f8("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 47: "; try { var_dump(f8("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 48: "; try { var_dump(f8(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 49: "; try { var_dump(f8("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 50: "; try { var_dump(f8("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 51: "; try { var_dump(f8("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 52: "; try { var_dump(f8("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 53: "; try { var_dump(f8("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 54: "; try { var_dump(f8("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 55: "; try { var_dump(f8("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 56: "; try { var_dump(f8("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 57: "; try { var_dump(f8("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 58: "; try { var_dump(f8("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 59: "; try { var_dump(f8("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 60: "; try { var_dump(f8("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 61: "; try { var_dump(f8("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 62: "; try { var_dump(f8(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 63: "; try { var_dump(f8("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 64: "; try { var_dump(f8("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 65: "; try { var_dump(f8("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 66: "; try { var_dump(f8(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 67: "; try { var_dump(f8("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 68: "; try { var_dump(f8("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 69: "; try { var_dump(f8(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 70: "; try { var_dump(f8("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 71: "; try { var_dump(f8("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 72: "; try { var_dump(f8("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 73: "; try { var_dump(f8("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 74: "; try { var_dump(f8("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 75: "; try { var_dump(f8("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 76: "; try { var_dump(f8("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 77: "; try { var_dump(f8("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 78: "; try { var_dump(f8(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 79: "; try { var_dump(f8(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 80: "; try { var_dump(f8(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 81: "; try { var_dump(f8([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 82: "; try { var_dump(f8([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "8 83: "; try { var_dump(f8(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 0: "; try { var_dump(f9(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 1: "; try { var_dump(f9(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 2: "; try { var_dump(f9(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 3: "; try { var_dump(f9(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 4: "; try { var_dump(f9(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 5: "; try { var_dump(f9(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 6: "; try { var_dump(f9(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 7: "; try { var_dump(f9(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 8: "; try { var_dump(f9(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 9: "; try { var_dump(f9(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 10: "; try { var_dump(f9(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 11: "; try { var_dump(f9(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 12: "; try { var_dump(f9(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 13: "; try { var_dump(f9(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 14: "; try { var_dump(f9(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 15: "; try { var_dump(f9(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 16: "; try { var_dump(f9(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 17: "; try { var_dump(f9(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 18: "; try { var_dump(f9(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 19: "; try { var_dump(f9(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 20: "; try { var_dump(f9(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 21: "; try { var_dump(f9(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 22: "; try { var_dump(f9(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 23: "; try { var_dump(f9(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 24: "; try { var_dump(f9(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 25: "; try { var_dump(f9(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 26: "; try { var_dump(f9(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 27: "; try { var_dump(f9(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 28: "; try { var_dump(f9(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 29: "; try { var_dump(f9(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 30: "; try { var_dump(f9("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 31: "; try { var_dump(f9("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 32: "; try { var_dump(f9("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 33: "; try { var_dump(f9("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 34: "; try { var_dump(f9(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 35: "; try { var_dump(f9("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 36: "; try { var_dump(f9("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 37: "; try { var_dump(f9("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 38: "; try { var_dump(f9("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 39: "; try { var_dump(f9("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 40: "; try { var_dump(f9("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 41: "; try { var_dump(f9("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 42: "; try { var_dump(f9(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 43: "; try { var_dump(f9("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 44: "; try { var_dump(f9("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 45: "; try { var_dump(f9("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 46: "; try { var_dump(f9("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 47: "; try { var_dump(f9("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 48: "; try { var_dump(f9(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 49: "; try { var_dump(f9("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 50: "; try { var_dump(f9("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 51: "; try { var_dump(f9("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 52: "; try { var_dump(f9("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 53: "; try { var_dump(f9("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 54: "; try { var_dump(f9("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 55: "; try { var_dump(f9("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 56: "; try { var_dump(f9("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 57: "; try { var_dump(f9("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 58: "; try { var_dump(f9("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 59: "; try { var_dump(f9("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 60: "; try { var_dump(f9("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 61: "; try { var_dump(f9("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 62: "; try { var_dump(f9(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 63: "; try { var_dump(f9("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 64: "; try { var_dump(f9("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 65: "; try { var_dump(f9("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 66: "; try { var_dump(f9(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 67: "; try { var_dump(f9("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 68: "; try { var_dump(f9("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 69: "; try { var_dump(f9(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 70: "; try { var_dump(f9("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 71: "; try { var_dump(f9("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 72: "; try { var_dump(f9("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 73: "; try { var_dump(f9("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 74: "; try { var_dump(f9("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 75: "; try { var_dump(f9("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 76: "; try { var_dump(f9("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 77: "; try { var_dump(f9("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 78: "; try { var_dump(f9(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 79: "; try { var_dump(f9(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 80: "; try { var_dump(f9(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 81: "; try { var_dump(f9([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 82: "; try { var_dump(f9([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9 83: "; try { var_dump(f9(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 0: "; try { var_dump(f10(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 1: "; try { var_dump(f10(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 2: "; try { var_dump(f10(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 3: "; try { var_dump(f10(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 4: "; try { var_dump(f10(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 5: "; try { var_dump(f10(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 6: "; try { var_dump(f10(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 7: "; try { var_dump(f10(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 8: "; try { var_dump(f10(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 9: "; try { var_dump(f10(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 10: "; try { var_dump(f10(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 11: "; try { var_dump(f10(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 12: "; try { var_dump(f10(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 13: "; try { var_dump(f10(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 14: "; try { var_dump(f10(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 15: "; try { var_dump(f10(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 16: "; try { var_dump(f10(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 17: "; try { var_dump(f10(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 18: "; try { var_dump(f10(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 19: "; try { var_dump(f10(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 20: "; try { var_dump(f10(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 21: "; try { var_dump(f10(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 22: "; try { var_dump(f10(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 23: "; try { var_dump(f10(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 24: "; try { var_dump(f10(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 25: "; try { var_dump(f10(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 26: "; try { var_dump(f10(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 27: "; try { var_dump(f10(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 28: "; try { var_dump(f10(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 29: "; try { var_dump(f10(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 30: "; try { var_dump(f10("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 31: "; try { var_dump(f10("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 32: "; try { var_dump(f10("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 33: "; try { var_dump(f10("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 34: "; try { var_dump(f10(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 35: "; try { var_dump(f10("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 36: "; try { var_dump(f10("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 37: "; try { var_dump(f10("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 38: "; try { var_dump(f10("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 39: "; try { var_dump(f10("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 40: "; try { var_dump(f10("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 41: "; try { var_dump(f10("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 42: "; try { var_dump(f10(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 43: "; try { var_dump(f10("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 44: "; try { var_dump(f10("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 45: "; try { var_dump(f10("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 46: "; try { var_dump(f10("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 47: "; try { var_dump(f10("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 48: "; try { var_dump(f10(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 49: "; try { var_dump(f10("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 50: "; try { var_dump(f10("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 51: "; try { var_dump(f10("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 52: "; try { var_dump(f10("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 53: "; try { var_dump(f10("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 54: "; try { var_dump(f10("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 55: "; try { var_dump(f10("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 56: "; try { var_dump(f10("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 57: "; try { var_dump(f10("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 58: "; try { var_dump(f10("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 59: "; try { var_dump(f10("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 60: "; try { var_dump(f10("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 61: "; try { var_dump(f10("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 62: "; try { var_dump(f10(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 63: "; try { var_dump(f10("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 64: "; try { var_dump(f10("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 65: "; try { var_dump(f10("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 66: "; try { var_dump(f10(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 67: "; try { var_dump(f10("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 68: "; try { var_dump(f10("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 69: "; try { var_dump(f10(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 70: "; try { var_dump(f10("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 71: "; try { var_dump(f10("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 72: "; try { var_dump(f10("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 73: "; try { var_dump(f10("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 74: "; try { var_dump(f10("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 75: "; try { var_dump(f10("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 76: "; try { var_dump(f10("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 77: "; try { var_dump(f10("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 78: "; try { var_dump(f10(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 79: "; try { var_dump(f10(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 80: "; try { var_dump(f10(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 81: "; try { var_dump(f10([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 82: "; try { var_dump(f10([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10 83: "; try { var_dump(f10(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 0: "; try { var_dump(f11(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 1: "; try { var_dump(f11(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 2: "; try { var_dump(f11(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 3: "; try { var_dump(f11(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 4: "; try { var_dump(f11(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 5: "; try { var_dump(f11(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 6: "; try { var_dump(f11(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 7: "; try { var_dump(f11(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 8: "; try { var_dump(f11(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 9: "; try { var_dump(f11(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 10: "; try { var_dump(f11(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 11: "; try { var_dump(f11(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 12: "; try { var_dump(f11(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 13: "; try { var_dump(f11(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 14: "; try { var_dump(f11(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 15: "; try { var_dump(f11(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 16: "; try { var_dump(f11(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 17: "; try { var_dump(f11(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 18: "; try { var_dump(f11(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 19: "; try { var_dump(f11(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 20: "; try { var_dump(f11(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 21: "; try { var_dump(f11(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 22: "; try { var_dump(f11(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 23: "; try { var_dump(f11(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 24: "; try { var_dump(f11(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 25: "; try { var_dump(f11(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 26: "; try { var_dump(f11(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 27: "; try { var_dump(f11(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 28: "; try { var_dump(f11(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 29: "; try { var_dump(f11(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 30: "; try { var_dump(f11("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 31: "; try { var_dump(f11("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 32: "; try { var_dump(f11("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 33: "; try { var_dump(f11("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 34: "; try { var_dump(f11(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 35: "; try { var_dump(f11("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 36: "; try { var_dump(f11("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 37: "; try { var_dump(f11("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 38: "; try { var_dump(f11("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 39: "; try { var_dump(f11("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 40: "; try { var_dump(f11("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 41: "; try { var_dump(f11("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 42: "; try { var_dump(f11(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 43: "; try { var_dump(f11("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 44: "; try { var_dump(f11("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 45: "; try { var_dump(f11("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 46: "; try { var_dump(f11("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 47: "; try { var_dump(f11("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 48: "; try { var_dump(f11(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 49: "; try { var_dump(f11("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 50: "; try { var_dump(f11("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 51: "; try { var_dump(f11("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 52: "; try { var_dump(f11("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 53: "; try { var_dump(f11("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 54: "; try { var_dump(f11("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 55: "; try { var_dump(f11("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 56: "; try { var_dump(f11("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 57: "; try { var_dump(f11("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 58: "; try { var_dump(f11("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 59: "; try { var_dump(f11("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 60: "; try { var_dump(f11("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 61: "; try { var_dump(f11("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 62: "; try { var_dump(f11(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 63: "; try { var_dump(f11("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 64: "; try { var_dump(f11("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 65: "; try { var_dump(f11("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 66: "; try { var_dump(f11(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 67: "; try { var_dump(f11("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 68: "; try { var_dump(f11("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 69: "; try { var_dump(f11(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 70: "; try { var_dump(f11("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 71: "; try { var_dump(f11("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 72: "; try { var_dump(f11("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 73: "; try { var_dump(f11("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 74: "; try { var_dump(f11("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 75: "; try { var_dump(f11("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 76: "; try { var_dump(f11("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 77: "; try { var_dump(f11("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 78: "; try { var_dump(f11(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 79: "; try { var_dump(f11(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 80: "; try { var_dump(f11(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 81: "; try { var_dump(f11([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 82: "; try { var_dump(f11([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11 83: "; try { var_dump(f11(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 0: "; try { var_dump(f12(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 1: "; try { var_dump(f12(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 2: "; try { var_dump(f12(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 3: "; try { var_dump(f12(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 4: "; try { var_dump(f12(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 5: "; try { var_dump(f12(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 6: "; try { var_dump(f12(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 7: "; try { var_dump(f12(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 8: "; try { var_dump(f12(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 9: "; try { var_dump(f12(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 10: "; try { var_dump(f12(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 11: "; try { var_dump(f12(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 12: "; try { var_dump(f12(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 13: "; try { var_dump(f12(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 14: "; try { var_dump(f12(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 15: "; try { var_dump(f12(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 16: "; try { var_dump(f12(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 17: "; try { var_dump(f12(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 18: "; try { var_dump(f12(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 19: "; try { var_dump(f12(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 20: "; try { var_dump(f12(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 21: "; try { var_dump(f12(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 22: "; try { var_dump(f12(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 23: "; try { var_dump(f12(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 24: "; try { var_dump(f12(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 25: "; try { var_dump(f12(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 26: "; try { var_dump(f12(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 27: "; try { var_dump(f12(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 28: "; try { var_dump(f12(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 29: "; try { var_dump(f12(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 30: "; try { var_dump(f12("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 31: "; try { var_dump(f12("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 32: "; try { var_dump(f12("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 33: "; try { var_dump(f12("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 34: "; try { var_dump(f12(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 35: "; try { var_dump(f12("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 36: "; try { var_dump(f12("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 37: "; try { var_dump(f12("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 38: "; try { var_dump(f12("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 39: "; try { var_dump(f12("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 40: "; try { var_dump(f12("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 41: "; try { var_dump(f12("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 42: "; try { var_dump(f12(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 43: "; try { var_dump(f12("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 44: "; try { var_dump(f12("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 45: "; try { var_dump(f12("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 46: "; try { var_dump(f12("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 47: "; try { var_dump(f12("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 48: "; try { var_dump(f12(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 49: "; try { var_dump(f12("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 50: "; try { var_dump(f12("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 51: "; try { var_dump(f12("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 52: "; try { var_dump(f12("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 53: "; try { var_dump(f12("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 54: "; try { var_dump(f12("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 55: "; try { var_dump(f12("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 56: "; try { var_dump(f12("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 57: "; try { var_dump(f12("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 58: "; try { var_dump(f12("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 59: "; try { var_dump(f12("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 60: "; try { var_dump(f12("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 61: "; try { var_dump(f12("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 62: "; try { var_dump(f12(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 63: "; try { var_dump(f12("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 64: "; try { var_dump(f12("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 65: "; try { var_dump(f12("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 66: "; try { var_dump(f12(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 67: "; try { var_dump(f12("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 68: "; try { var_dump(f12("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 69: "; try { var_dump(f12(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 70: "; try { var_dump(f12("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 71: "; try { var_dump(f12("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 72: "; try { var_dump(f12("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 73: "; try { var_dump(f12("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 74: "; try { var_dump(f12("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 75: "; try { var_dump(f12("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 76: "; try { var_dump(f12("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 77: "; try { var_dump(f12("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 78: "; try { var_dump(f12(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 79: "; try { var_dump(f12(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 80: "; try { var_dump(f12(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 81: "; try { var_dump(f12([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 82: "; try { var_dump(f12([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12 83: "; try { var_dump(f12(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 0: "; try { var_dump(f13(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 1: "; try { var_dump(f13(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 2: "; try { var_dump(f13(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 3: "; try { var_dump(f13(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 4: "; try { var_dump(f13(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 5: "; try { var_dump(f13(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 6: "; try { var_dump(f13(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 7: "; try { var_dump(f13(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 8: "; try { var_dump(f13(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 9: "; try { var_dump(f13(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 10: "; try { var_dump(f13(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 11: "; try { var_dump(f13(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 12: "; try { var_dump(f13(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 13: "; try { var_dump(f13(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 14: "; try { var_dump(f13(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 15: "; try { var_dump(f13(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 16: "; try { var_dump(f13(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 17: "; try { var_dump(f13(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 18: "; try { var_dump(f13(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 19: "; try { var_dump(f13(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 20: "; try { var_dump(f13(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 21: "; try { var_dump(f13(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 22: "; try { var_dump(f13(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 23: "; try { var_dump(f13(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 24: "; try { var_dump(f13(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 25: "; try { var_dump(f13(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 26: "; try { var_dump(f13(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 27: "; try { var_dump(f13(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 28: "; try { var_dump(f13(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 29: "; try { var_dump(f13(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 30: "; try { var_dump(f13("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 31: "; try { var_dump(f13("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 32: "; try { var_dump(f13("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 33: "; try { var_dump(f13("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 34: "; try { var_dump(f13(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 35: "; try { var_dump(f13("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 36: "; try { var_dump(f13("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 37: "; try { var_dump(f13("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 38: "; try { var_dump(f13("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 39: "; try { var_dump(f13("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 40: "; try { var_dump(f13("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 41: "; try { var_dump(f13("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 42: "; try { var_dump(f13(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 43: "; try { var_dump(f13("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 44: "; try { var_dump(f13("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 45: "; try { var_dump(f13("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 46: "; try { var_dump(f13("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 47: "; try { var_dump(f13("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 48: "; try { var_dump(f13(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 49: "; try { var_dump(f13("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 50: "; try { var_dump(f13("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 51: "; try { var_dump(f13("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 52: "; try { var_dump(f13("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 53: "; try { var_dump(f13("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 54: "; try { var_dump(f13("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 55: "; try { var_dump(f13("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 56: "; try { var_dump(f13("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 57: "; try { var_dump(f13("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 58: "; try { var_dump(f13("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 59: "; try { var_dump(f13("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 60: "; try { var_dump(f13("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 61: "; try { var_dump(f13("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 62: "; try { var_dump(f13(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 63: "; try { var_dump(f13("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 64: "; try { var_dump(f13("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 65: "; try { var_dump(f13("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 66: "; try { var_dump(f13(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 67: "; try { var_dump(f13("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 68: "; try { var_dump(f13("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 69: "; try { var_dump(f13(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 70: "; try { var_dump(f13("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 71: "; try { var_dump(f13("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 72: "; try { var_dump(f13("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 73: "; try { var_dump(f13("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 74: "; try { var_dump(f13("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 75: "; try { var_dump(f13("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 76: "; try { var_dump(f13("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 77: "; try { var_dump(f13("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 78: "; try { var_dump(f13(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 79: "; try { var_dump(f13(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 80: "; try { var_dump(f13(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 81: "; try { var_dump(f13([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 82: "; try { var_dump(f13([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "13 83: "; try { var_dump(f13(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 0: "; try { var_dump(f14(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 1: "; try { var_dump(f14(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 2: "; try { var_dump(f14(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 3: "; try { var_dump(f14(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 4: "; try { var_dump(f14(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 5: "; try { var_dump(f14(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 6: "; try { var_dump(f14(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 7: "; try { var_dump(f14(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 8: "; try { var_dump(f14(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 9: "; try { var_dump(f14(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 10: "; try { var_dump(f14(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 11: "; try { var_dump(f14(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 12: "; try { var_dump(f14(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 13: "; try { var_dump(f14(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 14: "; try { var_dump(f14(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 15: "; try { var_dump(f14(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 16: "; try { var_dump(f14(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 17: "; try { var_dump(f14(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 18: "; try { var_dump(f14(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 19: "; try { var_dump(f14(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 20: "; try { var_dump(f14(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 21: "; try { var_dump(f14(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 22: "; try { var_dump(f14(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 23: "; try { var_dump(f14(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 24: "; try { var_dump(f14(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 25: "; try { var_dump(f14(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 26: "; try { var_dump(f14(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 27: "; try { var_dump(f14(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 28: "; try { var_dump(f14(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 29: "; try { var_dump(f14(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 30: "; try { var_dump(f14("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 31: "; try { var_dump(f14("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 32: "; try { var_dump(f14("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 33: "; try { var_dump(f14("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 34: "; try { var_dump(f14(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 35: "; try { var_dump(f14("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 36: "; try { var_dump(f14("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 37: "; try { var_dump(f14("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 38: "; try { var_dump(f14("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 39: "; try { var_dump(f14("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 40: "; try { var_dump(f14("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 41: "; try { var_dump(f14("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 42: "; try { var_dump(f14(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 43: "; try { var_dump(f14("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 44: "; try { var_dump(f14("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 45: "; try { var_dump(f14("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 46: "; try { var_dump(f14("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 47: "; try { var_dump(f14("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 48: "; try { var_dump(f14(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 49: "; try { var_dump(f14("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 50: "; try { var_dump(f14("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 51: "; try { var_dump(f14("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 52: "; try { var_dump(f14("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 53: "; try { var_dump(f14("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 54: "; try { var_dump(f14("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 55: "; try { var_dump(f14("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 56: "; try { var_dump(f14("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 57: "; try { var_dump(f14("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 58: "; try { var_dump(f14("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 59: "; try { var_dump(f14("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 60: "; try { var_dump(f14("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 61: "; try { var_dump(f14("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 62: "; try { var_dump(f14(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 63: "; try { var_dump(f14("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 64: "; try { var_dump(f14("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 65: "; try { var_dump(f14("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 66: "; try { var_dump(f14(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 67: "; try { var_dump(f14("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 68: "; try { var_dump(f14("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 69: "; try { var_dump(f14(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 70: "; try { var_dump(f14("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 71: "; try { var_dump(f14("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 72: "; try { var_dump(f14("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 73: "; try { var_dump(f14("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 74: "; try { var_dump(f14("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 75: "; try { var_dump(f14("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 76: "; try { var_dump(f14("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 77: "; try { var_dump(f14("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 78: "; try { var_dump(f14(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 79: "; try { var_dump(f14(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 80: "; try { var_dump(f14(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 81: "; try { var_dump(f14([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 82: "; try { var_dump(f14([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14 83: "; try { var_dump(f14(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 0: "; try { var_dump(f15(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 1: "; try { var_dump(f15(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 2: "; try { var_dump(f15(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 3: "; try { var_dump(f15(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 4: "; try { var_dump(f15(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 5: "; try { var_dump(f15(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 6: "; try { var_dump(f15(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 7: "; try { var_dump(f15(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 8: "; try { var_dump(f15(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 9: "; try { var_dump(f15(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 10: "; try { var_dump(f15(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 11: "; try { var_dump(f15(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 12: "; try { var_dump(f15(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 13: "; try { var_dump(f15(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 14: "; try { var_dump(f15(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 15: "; try { var_dump(f15(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 16: "; try { var_dump(f15(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 17: "; try { var_dump(f15(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 18: "; try { var_dump(f15(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 19: "; try { var_dump(f15(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 20: "; try { var_dump(f15(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 21: "; try { var_dump(f15(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 22: "; try { var_dump(f15(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 23: "; try { var_dump(f15(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 24: "; try { var_dump(f15(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 25: "; try { var_dump(f15(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 26: "; try { var_dump(f15(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 27: "; try { var_dump(f15(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 28: "; try { var_dump(f15(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 29: "; try { var_dump(f15(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 30: "; try { var_dump(f15("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 31: "; try { var_dump(f15("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 32: "; try { var_dump(f15("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 33: "; try { var_dump(f15("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 34: "; try { var_dump(f15(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 35: "; try { var_dump(f15("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 36: "; try { var_dump(f15("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 37: "; try { var_dump(f15("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 38: "; try { var_dump(f15("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 39: "; try { var_dump(f15("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 40: "; try { var_dump(f15("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 41: "; try { var_dump(f15("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 42: "; try { var_dump(f15(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 43: "; try { var_dump(f15("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 44: "; try { var_dump(f15("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 45: "; try { var_dump(f15("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 46: "; try { var_dump(f15("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 47: "; try { var_dump(f15("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 48: "; try { var_dump(f15(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 49: "; try { var_dump(f15("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 50: "; try { var_dump(f15("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 51: "; try { var_dump(f15("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 52: "; try { var_dump(f15("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 53: "; try { var_dump(f15("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 54: "; try { var_dump(f15("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 55: "; try { var_dump(f15("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 56: "; try { var_dump(f15("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 57: "; try { var_dump(f15("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 58: "; try { var_dump(f15("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 59: "; try { var_dump(f15("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 60: "; try { var_dump(f15("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 61: "; try { var_dump(f15("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 62: "; try { var_dump(f15(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 63: "; try { var_dump(f15("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 64: "; try { var_dump(f15("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 65: "; try { var_dump(f15("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 66: "; try { var_dump(f15(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 67: "; try { var_dump(f15("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 68: "; try { var_dump(f15("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 69: "; try { var_dump(f15(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 70: "; try { var_dump(f15("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 71: "; try { var_dump(f15("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 72: "; try { var_dump(f15("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 73: "; try { var_dump(f15("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 74: "; try { var_dump(f15("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 75: "; try { var_dump(f15("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 76: "; try { var_dump(f15("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 77: "; try { var_dump(f15("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 78: "; try { var_dump(f15(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 79: "; try { var_dump(f15(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 80: "; try { var_dump(f15(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 81: "; try { var_dump(f15([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 82: "; try { var_dump(f15([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "15 83: "; try { var_dump(f15(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 0: "; try { var_dump(f16(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 1: "; try { var_dump(f16(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 2: "; try { var_dump(f16(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 3: "; try { var_dump(f16(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 4: "; try { var_dump(f16(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 5: "; try { var_dump(f16(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 6: "; try { var_dump(f16(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 7: "; try { var_dump(f16(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 8: "; try { var_dump(f16(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 9: "; try { var_dump(f16(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 10: "; try { var_dump(f16(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 11: "; try { var_dump(f16(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 12: "; try { var_dump(f16(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 13: "; try { var_dump(f16(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 14: "; try { var_dump(f16(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 15: "; try { var_dump(f16(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 16: "; try { var_dump(f16(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 17: "; try { var_dump(f16(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 18: "; try { var_dump(f16(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 19: "; try { var_dump(f16(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 20: "; try { var_dump(f16(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 21: "; try { var_dump(f16(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 22: "; try { var_dump(f16(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 23: "; try { var_dump(f16(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 24: "; try { var_dump(f16(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 25: "; try { var_dump(f16(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 26: "; try { var_dump(f16(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 27: "; try { var_dump(f16(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 28: "; try { var_dump(f16(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 29: "; try { var_dump(f16(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 30: "; try { var_dump(f16("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 31: "; try { var_dump(f16("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 32: "; try { var_dump(f16("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 33: "; try { var_dump(f16("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 34: "; try { var_dump(f16(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 35: "; try { var_dump(f16("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 36: "; try { var_dump(f16("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 37: "; try { var_dump(f16("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 38: "; try { var_dump(f16("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 39: "; try { var_dump(f16("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 40: "; try { var_dump(f16("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 41: "; try { var_dump(f16("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 42: "; try { var_dump(f16(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 43: "; try { var_dump(f16("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 44: "; try { var_dump(f16("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 45: "; try { var_dump(f16("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 46: "; try { var_dump(f16("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 47: "; try { var_dump(f16("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 48: "; try { var_dump(f16(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 49: "; try { var_dump(f16("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 50: "; try { var_dump(f16("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 51: "; try { var_dump(f16("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 52: "; try { var_dump(f16("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 53: "; try { var_dump(f16("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 54: "; try { var_dump(f16("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 55: "; try { var_dump(f16("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 56: "; try { var_dump(f16("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 57: "; try { var_dump(f16("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 58: "; try { var_dump(f16("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 59: "; try { var_dump(f16("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 60: "; try { var_dump(f16("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 61: "; try { var_dump(f16("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 62: "; try { var_dump(f16(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 63: "; try { var_dump(f16("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 64: "; try { var_dump(f16("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 65: "; try { var_dump(f16("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 66: "; try { var_dump(f16(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 67: "; try { var_dump(f16("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 68: "; try { var_dump(f16("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 69: "; try { var_dump(f16(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 70: "; try { var_dump(f16("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 71: "; try { var_dump(f16("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 72: "; try { var_dump(f16("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 73: "; try { var_dump(f16("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 74: "; try { var_dump(f16("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 75: "; try { var_dump(f16("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 76: "; try { var_dump(f16("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 77: "; try { var_dump(f16("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 78: "; try { var_dump(f16(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 79: "; try { var_dump(f16(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 80: "; try { var_dump(f16(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 81: "; try { var_dump(f16([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 82: "; try { var_dump(f16([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "16 83: "; try { var_dump(f16(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 0: "; try { var_dump(f17(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 1: "; try { var_dump(f17(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 2: "; try { var_dump(f17(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 3: "; try { var_dump(f17(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 4: "; try { var_dump(f17(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 5: "; try { var_dump(f17(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 6: "; try { var_dump(f17(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 7: "; try { var_dump(f17(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 8: "; try { var_dump(f17(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 9: "; try { var_dump(f17(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 10: "; try { var_dump(f17(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 11: "; try { var_dump(f17(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 12: "; try { var_dump(f17(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 13: "; try { var_dump(f17(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 14: "; try { var_dump(f17(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 15: "; try { var_dump(f17(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 16: "; try { var_dump(f17(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 17: "; try { var_dump(f17(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 18: "; try { var_dump(f17(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 19: "; try { var_dump(f17(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 20: "; try { var_dump(f17(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 21: "; try { var_dump(f17(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 22: "; try { var_dump(f17(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 23: "; try { var_dump(f17(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 24: "; try { var_dump(f17(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 25: "; try { var_dump(f17(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 26: "; try { var_dump(f17(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 27: "; try { var_dump(f17(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 28: "; try { var_dump(f17(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 29: "; try { var_dump(f17(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 30: "; try { var_dump(f17("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 31: "; try { var_dump(f17("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 32: "; try { var_dump(f17("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 33: "; try { var_dump(f17("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 34: "; try { var_dump(f17(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 35: "; try { var_dump(f17("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 36: "; try { var_dump(f17("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 37: "; try { var_dump(f17("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 38: "; try { var_dump(f17("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 39: "; try { var_dump(f17("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 40: "; try { var_dump(f17("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 41: "; try { var_dump(f17("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 42: "; try { var_dump(f17(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 43: "; try { var_dump(f17("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 44: "; try { var_dump(f17("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 45: "; try { var_dump(f17("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 46: "; try { var_dump(f17("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 47: "; try { var_dump(f17("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 48: "; try { var_dump(f17(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 49: "; try { var_dump(f17("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 50: "; try { var_dump(f17("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 51: "; try { var_dump(f17("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 52: "; try { var_dump(f17("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 53: "; try { var_dump(f17("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 54: "; try { var_dump(f17("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 55: "; try { var_dump(f17("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 56: "; try { var_dump(f17("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 57: "; try { var_dump(f17("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 58: "; try { var_dump(f17("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 59: "; try { var_dump(f17("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 60: "; try { var_dump(f17("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 61: "; try { var_dump(f17("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 62: "; try { var_dump(f17(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 63: "; try { var_dump(f17("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 64: "; try { var_dump(f17("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 65: "; try { var_dump(f17("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 66: "; try { var_dump(f17(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 67: "; try { var_dump(f17("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 68: "; try { var_dump(f17("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 69: "; try { var_dump(f17(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 70: "; try { var_dump(f17("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 71: "; try { var_dump(f17("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 72: "; try { var_dump(f17("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 73: "; try { var_dump(f17("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 74: "; try { var_dump(f17("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 75: "; try { var_dump(f17("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 76: "; try { var_dump(f17("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 77: "; try { var_dump(f17("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 78: "; try { var_dump(f17(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 79: "; try { var_dump(f17(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 80: "; try { var_dump(f17(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 81: "; try { var_dump(f17([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 82: "; try { var_dump(f17([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "17 83: "; try { var_dump(f17(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 0: "; try { var_dump(f18(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 1: "; try { var_dump(f18(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 2: "; try { var_dump(f18(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 3: "; try { var_dump(f18(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 4: "; try { var_dump(f18(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 5: "; try { var_dump(f18(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 6: "; try { var_dump(f18(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 7: "; try { var_dump(f18(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 8: "; try { var_dump(f18(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 9: "; try { var_dump(f18(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 10: "; try { var_dump(f18(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 11: "; try { var_dump(f18(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 12: "; try { var_dump(f18(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 13: "; try { var_dump(f18(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 14: "; try { var_dump(f18(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 15: "; try { var_dump(f18(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 16: "; try { var_dump(f18(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 17: "; try { var_dump(f18(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 18: "; try { var_dump(f18(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 19: "; try { var_dump(f18(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 20: "; try { var_dump(f18(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 21: "; try { var_dump(f18(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 22: "; try { var_dump(f18(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 23: "; try { var_dump(f18(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 24: "; try { var_dump(f18(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 25: "; try { var_dump(f18(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 26: "; try { var_dump(f18(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 27: "; try { var_dump(f18(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 28: "; try { var_dump(f18(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 29: "; try { var_dump(f18(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 30: "; try { var_dump(f18("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 31: "; try { var_dump(f18("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 32: "; try { var_dump(f18("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 33: "; try { var_dump(f18("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 34: "; try { var_dump(f18(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 35: "; try { var_dump(f18("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 36: "; try { var_dump(f18("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 37: "; try { var_dump(f18("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 38: "; try { var_dump(f18("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 39: "; try { var_dump(f18("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 40: "; try { var_dump(f18("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 41: "; try { var_dump(f18("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 42: "; try { var_dump(f18(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 43: "; try { var_dump(f18("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 44: "; try { var_dump(f18("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 45: "; try { var_dump(f18("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 46: "; try { var_dump(f18("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 47: "; try { var_dump(f18("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 48: "; try { var_dump(f18(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 49: "; try { var_dump(f18("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 50: "; try { var_dump(f18("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 51: "; try { var_dump(f18("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 52: "; try { var_dump(f18("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 53: "; try { var_dump(f18("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 54: "; try { var_dump(f18("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 55: "; try { var_dump(f18("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 56: "; try { var_dump(f18("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 57: "; try { var_dump(f18("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 58: "; try { var_dump(f18("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 59: "; try { var_dump(f18("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 60: "; try { var_dump(f18("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 61: "; try { var_dump(f18("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 62: "; try { var_dump(f18(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 63: "; try { var_dump(f18("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 64: "; try { var_dump(f18("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 65: "; try { var_dump(f18("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 66: "; try { var_dump(f18(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 67: "; try { var_dump(f18("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 68: "; try { var_dump(f18("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 69: "; try { var_dump(f18(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 70: "; try { var_dump(f18("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 71: "; try { var_dump(f18("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 72: "; try { var_dump(f18("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 73: "; try { var_dump(f18("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 74: "; try { var_dump(f18("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 75: "; try { var_dump(f18("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 76: "; try { var_dump(f18("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 77: "; try { var_dump(f18("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 78: "; try { var_dump(f18(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 79: "; try { var_dump(f18(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 80: "; try { var_dump(f18(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 81: "; try { var_dump(f18([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 82: "; try { var_dump(f18([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "18 83: "; try { var_dump(f18(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 0: "; try { var_dump(f19(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 1: "; try { var_dump(f19(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 2: "; try { var_dump(f19(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 3: "; try { var_dump(f19(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 4: "; try { var_dump(f19(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 5: "; try { var_dump(f19(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 6: "; try { var_dump(f19(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 7: "; try { var_dump(f19(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 8: "; try { var_dump(f19(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 9: "; try { var_dump(f19(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 10: "; try { var_dump(f19(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 11: "; try { var_dump(f19(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 12: "; try { var_dump(f19(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 13: "; try { var_dump(f19(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 14: "; try { var_dump(f19(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 15: "; try { var_dump(f19(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 16: "; try { var_dump(f19(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 17: "; try { var_dump(f19(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 18: "; try { var_dump(f19(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 19: "; try { var_dump(f19(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 20: "; try { var_dump(f19(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 21: "; try { var_dump(f19(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 22: "; try { var_dump(f19(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 23: "; try { var_dump(f19(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 24: "; try { var_dump(f19(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 25: "; try { var_dump(f19(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 26: "; try { var_dump(f19(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 27: "; try { var_dump(f19(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 28: "; try { var_dump(f19(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 29: "; try { var_dump(f19(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 30: "; try { var_dump(f19("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 31: "; try { var_dump(f19("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 32: "; try { var_dump(f19("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 33: "; try { var_dump(f19("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 34: "; try { var_dump(f19(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 35: "; try { var_dump(f19("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 36: "; try { var_dump(f19("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 37: "; try { var_dump(f19("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 38: "; try { var_dump(f19("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 39: "; try { var_dump(f19("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 40: "; try { var_dump(f19("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 41: "; try { var_dump(f19("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 42: "; try { var_dump(f19(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 43: "; try { var_dump(f19("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 44: "; try { var_dump(f19("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 45: "; try { var_dump(f19("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 46: "; try { var_dump(f19("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 47: "; try { var_dump(f19("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 48: "; try { var_dump(f19(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 49: "; try { var_dump(f19("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 50: "; try { var_dump(f19("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 51: "; try { var_dump(f19("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 52: "; try { var_dump(f19("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 53: "; try { var_dump(f19("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 54: "; try { var_dump(f19("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 55: "; try { var_dump(f19("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 56: "; try { var_dump(f19("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 57: "; try { var_dump(f19("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 58: "; try { var_dump(f19("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 59: "; try { var_dump(f19("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 60: "; try { var_dump(f19("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 61: "; try { var_dump(f19("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 62: "; try { var_dump(f19(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 63: "; try { var_dump(f19("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 64: "; try { var_dump(f19("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 65: "; try { var_dump(f19("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 66: "; try { var_dump(f19(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 67: "; try { var_dump(f19("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 68: "; try { var_dump(f19("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 69: "; try { var_dump(f19(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 70: "; try { var_dump(f19("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 71: "; try { var_dump(f19("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 72: "; try { var_dump(f19("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 73: "; try { var_dump(f19("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 74: "; try { var_dump(f19("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 75: "; try { var_dump(f19("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 76: "; try { var_dump(f19("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 77: "; try { var_dump(f19("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 78: "; try { var_dump(f19(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 79: "; try { var_dump(f19(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 80: "; try { var_dump(f19(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 81: "; try { var_dump(f19([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 82: "; try { var_dump(f19([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "19 83: "; try { var_dump(f19(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 0: "; try { var_dump(f20(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 1: "; try { var_dump(f20(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 2: "; try { var_dump(f20(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 3: "; try { var_dump(f20(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 4: "; try { var_dump(f20(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 5: "; try { var_dump(f20(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 6: "; try { var_dump(f20(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 7: "; try { var_dump(f20(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 8: "; try { var_dump(f20(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 9: "; try { var_dump(f20(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 10: "; try { var_dump(f20(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 11: "; try { var_dump(f20(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 12: "; try { var_dump(f20(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 13: "; try { var_dump(f20(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 14: "; try { var_dump(f20(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 15: "; try { var_dump(f20(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 16: "; try { var_dump(f20(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 17: "; try { var_dump(f20(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 18: "; try { var_dump(f20(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 19: "; try { var_dump(f20(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 20: "; try { var_dump(f20(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 21: "; try { var_dump(f20(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 22: "; try { var_dump(f20(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 23: "; try { var_dump(f20(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 24: "; try { var_dump(f20(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 25: "; try { var_dump(f20(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 26: "; try { var_dump(f20(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 27: "; try { var_dump(f20(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 28: "; try { var_dump(f20(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 29: "; try { var_dump(f20(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 30: "; try { var_dump(f20("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 31: "; try { var_dump(f20("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 32: "; try { var_dump(f20("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 33: "; try { var_dump(f20("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 34: "; try { var_dump(f20(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 35: "; try { var_dump(f20("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 36: "; try { var_dump(f20("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 37: "; try { var_dump(f20("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 38: "; try { var_dump(f20("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 39: "; try { var_dump(f20("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 40: "; try { var_dump(f20("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 41: "; try { var_dump(f20("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 42: "; try { var_dump(f20(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 43: "; try { var_dump(f20("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 44: "; try { var_dump(f20("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 45: "; try { var_dump(f20("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 46: "; try { var_dump(f20("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 47: "; try { var_dump(f20("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 48: "; try { var_dump(f20(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 49: "; try { var_dump(f20("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 50: "; try { var_dump(f20("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 51: "; try { var_dump(f20("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 52: "; try { var_dump(f20("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 53: "; try { var_dump(f20("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 54: "; try { var_dump(f20("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 55: "; try { var_dump(f20("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 56: "; try { var_dump(f20("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 57: "; try { var_dump(f20("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 58: "; try { var_dump(f20("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 59: "; try { var_dump(f20("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 60: "; try { var_dump(f20("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 61: "; try { var_dump(f20("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 62: "; try { var_dump(f20(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 63: "; try { var_dump(f20("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 64: "; try { var_dump(f20("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 65: "; try { var_dump(f20("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 66: "; try { var_dump(f20(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 67: "; try { var_dump(f20("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 68: "; try { var_dump(f20("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 69: "; try { var_dump(f20(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 70: "; try { var_dump(f20("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 71: "; try { var_dump(f20("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 72: "; try { var_dump(f20("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 73: "; try { var_dump(f20("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 74: "; try { var_dump(f20("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 75: "; try { var_dump(f20("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 76: "; try { var_dump(f20("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 77: "; try { var_dump(f20("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 78: "; try { var_dump(f20(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 79: "; try { var_dump(f20(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 80: "; try { var_dump(f20(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 81: "; try { var_dump(f20([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 82: "; try { var_dump(f20([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "20 83: "; try { var_dump(f20(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 0: "; try { var_dump(f21(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 1: "; try { var_dump(f21(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 2: "; try { var_dump(f21(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 3: "; try { var_dump(f21(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 4: "; try { var_dump(f21(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 5: "; try { var_dump(f21(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 6: "; try { var_dump(f21(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 7: "; try { var_dump(f21(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 8: "; try { var_dump(f21(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 9: "; try { var_dump(f21(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 10: "; try { var_dump(f21(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 11: "; try { var_dump(f21(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 12: "; try { var_dump(f21(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 13: "; try { var_dump(f21(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 14: "; try { var_dump(f21(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 15: "; try { var_dump(f21(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 16: "; try { var_dump(f21(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 17: "; try { var_dump(f21(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 18: "; try { var_dump(f21(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 19: "; try { var_dump(f21(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 20: "; try { var_dump(f21(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 21: "; try { var_dump(f21(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 22: "; try { var_dump(f21(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 23: "; try { var_dump(f21(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 24: "; try { var_dump(f21(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 25: "; try { var_dump(f21(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 26: "; try { var_dump(f21(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 27: "; try { var_dump(f21(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 28: "; try { var_dump(f21(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 29: "; try { var_dump(f21(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 30: "; try { var_dump(f21("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 31: "; try { var_dump(f21("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 32: "; try { var_dump(f21("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 33: "; try { var_dump(f21("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 34: "; try { var_dump(f21(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 35: "; try { var_dump(f21("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 36: "; try { var_dump(f21("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 37: "; try { var_dump(f21("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 38: "; try { var_dump(f21("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 39: "; try { var_dump(f21("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 40: "; try { var_dump(f21("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 41: "; try { var_dump(f21("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 42: "; try { var_dump(f21(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 43: "; try { var_dump(f21("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 44: "; try { var_dump(f21("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 45: "; try { var_dump(f21("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 46: "; try { var_dump(f21("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 47: "; try { var_dump(f21("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 48: "; try { var_dump(f21(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 49: "; try { var_dump(f21("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 50: "; try { var_dump(f21("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 51: "; try { var_dump(f21("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 52: "; try { var_dump(f21("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 53: "; try { var_dump(f21("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 54: "; try { var_dump(f21("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 55: "; try { var_dump(f21("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 56: "; try { var_dump(f21("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 57: "; try { var_dump(f21("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 58: "; try { var_dump(f21("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 59: "; try { var_dump(f21("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 60: "; try { var_dump(f21("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 61: "; try { var_dump(f21("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 62: "; try { var_dump(f21(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 63: "; try { var_dump(f21("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 64: "; try { var_dump(f21("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 65: "; try { var_dump(f21("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 66: "; try { var_dump(f21(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 67: "; try { var_dump(f21("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 68: "; try { var_dump(f21("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 69: "; try { var_dump(f21(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 70: "; try { var_dump(f21("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 71: "; try { var_dump(f21("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 72: "; try { var_dump(f21("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 73: "; try { var_dump(f21("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 74: "; try { var_dump(f21("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 75: "; try { var_dump(f21("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 76: "; try { var_dump(f21("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 77: "; try { var_dump(f21("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 78: "; try { var_dump(f21(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 79: "; try { var_dump(f21(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 80: "; try { var_dump(f21(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 81: "; try { var_dump(f21([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 82: "; try { var_dump(f21([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "21 83: "; try { var_dump(f21(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 0: "; try { var_dump(f22(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 1: "; try { var_dump(f22(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 2: "; try { var_dump(f22(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 3: "; try { var_dump(f22(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 4: "; try { var_dump(f22(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 5: "; try { var_dump(f22(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 6: "; try { var_dump(f22(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 7: "; try { var_dump(f22(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 8: "; try { var_dump(f22(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 9: "; try { var_dump(f22(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 10: "; try { var_dump(f22(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 11: "; try { var_dump(f22(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 12: "; try { var_dump(f22(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 13: "; try { var_dump(f22(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 14: "; try { var_dump(f22(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 15: "; try { var_dump(f22(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 16: "; try { var_dump(f22(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 17: "; try { var_dump(f22(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 18: "; try { var_dump(f22(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 19: "; try { var_dump(f22(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 20: "; try { var_dump(f22(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 21: "; try { var_dump(f22(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 22: "; try { var_dump(f22(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 23: "; try { var_dump(f22(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 24: "; try { var_dump(f22(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 25: "; try { var_dump(f22(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 26: "; try { var_dump(f22(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 27: "; try { var_dump(f22(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 28: "; try { var_dump(f22(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 29: "; try { var_dump(f22(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 30: "; try { var_dump(f22("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 31: "; try { var_dump(f22("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 32: "; try { var_dump(f22("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 33: "; try { var_dump(f22("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 34: "; try { var_dump(f22(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 35: "; try { var_dump(f22("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 36: "; try { var_dump(f22("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 37: "; try { var_dump(f22("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 38: "; try { var_dump(f22("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 39: "; try { var_dump(f22("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 40: "; try { var_dump(f22("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 41: "; try { var_dump(f22("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 42: "; try { var_dump(f22(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 43: "; try { var_dump(f22("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 44: "; try { var_dump(f22("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 45: "; try { var_dump(f22("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 46: "; try { var_dump(f22("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 47: "; try { var_dump(f22("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 48: "; try { var_dump(f22(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 49: "; try { var_dump(f22("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 50: "; try { var_dump(f22("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 51: "; try { var_dump(f22("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 52: "; try { var_dump(f22("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 53: "; try { var_dump(f22("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 54: "; try { var_dump(f22("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 55: "; try { var_dump(f22("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 56: "; try { var_dump(f22("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 57: "; try { var_dump(f22("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 58: "; try { var_dump(f22("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 59: "; try { var_dump(f22("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 60: "; try { var_dump(f22("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 61: "; try { var_dump(f22("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 62: "; try { var_dump(f22(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 63: "; try { var_dump(f22("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 64: "; try { var_dump(f22("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 65: "; try { var_dump(f22("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 66: "; try { var_dump(f22(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 67: "; try { var_dump(f22("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 68: "; try { var_dump(f22("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 69: "; try { var_dump(f22(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 70: "; try { var_dump(f22("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 71: "; try { var_dump(f22("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 72: "; try { var_dump(f22("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 73: "; try { var_dump(f22("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 74: "; try { var_dump(f22("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 75: "; try { var_dump(f22("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 76: "; try { var_dump(f22("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 77: "; try { var_dump(f22("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 78: "; try { var_dump(f22(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 79: "; try { var_dump(f22(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 80: "; try { var_dump(f22(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 81: "; try { var_dump(f22([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 82: "; try { var_dump(f22([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "22 83: "; try { var_dump(f22(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 0: "; try { var_dump(f23(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 1: "; try { var_dump(f23(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 2: "; try { var_dump(f23(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 3: "; try { var_dump(f23(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 4: "; try { var_dump(f23(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 5: "; try { var_dump(f23(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 6: "; try { var_dump(f23(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 7: "; try { var_dump(f23(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 8: "; try { var_dump(f23(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 9: "; try { var_dump(f23(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 10: "; try { var_dump(f23(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 11: "; try { var_dump(f23(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 12: "; try { var_dump(f23(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 13: "; try { var_dump(f23(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 14: "; try { var_dump(f23(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 15: "; try { var_dump(f23(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 16: "; try { var_dump(f23(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 17: "; try { var_dump(f23(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 18: "; try { var_dump(f23(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 19: "; try { var_dump(f23(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 20: "; try { var_dump(f23(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 21: "; try { var_dump(f23(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 22: "; try { var_dump(f23(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 23: "; try { var_dump(f23(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 24: "; try { var_dump(f23(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 25: "; try { var_dump(f23(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 26: "; try { var_dump(f23(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 27: "; try { var_dump(f23(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 28: "; try { var_dump(f23(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 29: "; try { var_dump(f23(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 30: "; try { var_dump(f23("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 31: "; try { var_dump(f23("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 32: "; try { var_dump(f23("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 33: "; try { var_dump(f23("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 34: "; try { var_dump(f23(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 35: "; try { var_dump(f23("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 36: "; try { var_dump(f23("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 37: "; try { var_dump(f23("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 38: "; try { var_dump(f23("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 39: "; try { var_dump(f23("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 40: "; try { var_dump(f23("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 41: "; try { var_dump(f23("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 42: "; try { var_dump(f23(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 43: "; try { var_dump(f23("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 44: "; try { var_dump(f23("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 45: "; try { var_dump(f23("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 46: "; try { var_dump(f23("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 47: "; try { var_dump(f23("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 48: "; try { var_dump(f23(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 49: "; try { var_dump(f23("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 50: "; try { var_dump(f23("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 51: "; try { var_dump(f23("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 52: "; try { var_dump(f23("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 53: "; try { var_dump(f23("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 54: "; try { var_dump(f23("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 55: "; try { var_dump(f23("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 56: "; try { var_dump(f23("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 57: "; try { var_dump(f23("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 58: "; try { var_dump(f23("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 59: "; try { var_dump(f23("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 60: "; try { var_dump(f23("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 61: "; try { var_dump(f23("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 62: "; try { var_dump(f23(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 63: "; try { var_dump(f23("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 64: "; try { var_dump(f23("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 65: "; try { var_dump(f23("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 66: "; try { var_dump(f23(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 67: "; try { var_dump(f23("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 68: "; try { var_dump(f23("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 69: "; try { var_dump(f23(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 70: "; try { var_dump(f23("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 71: "; try { var_dump(f23("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 72: "; try { var_dump(f23("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 73: "; try { var_dump(f23("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 74: "; try { var_dump(f23("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 75: "; try { var_dump(f23("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 76: "; try { var_dump(f23("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 77: "; try { var_dump(f23("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 78: "; try { var_dump(f23(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 79: "; try { var_dump(f23(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 80: "; try { var_dump(f23(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 81: "; try { var_dump(f23([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 82: "; try { var_dump(f23([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "23 83: "; try { var_dump(f23(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 0: "; try { var_dump(f24(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 1: "; try { var_dump(f24(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 2: "; try { var_dump(f24(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 3: "; try { var_dump(f24(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 4: "; try { var_dump(f24(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 5: "; try { var_dump(f24(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 6: "; try { var_dump(f24(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 7: "; try { var_dump(f24(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 8: "; try { var_dump(f24(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 9: "; try { var_dump(f24(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 10: "; try { var_dump(f24(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 11: "; try { var_dump(f24(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 12: "; try { var_dump(f24(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 13: "; try { var_dump(f24(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 14: "; try { var_dump(f24(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 15: "; try { var_dump(f24(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 16: "; try { var_dump(f24(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 17: "; try { var_dump(f24(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 18: "; try { var_dump(f24(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 19: "; try { var_dump(f24(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 20: "; try { var_dump(f24(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 21: "; try { var_dump(f24(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 22: "; try { var_dump(f24(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 23: "; try { var_dump(f24(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 24: "; try { var_dump(f24(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 25: "; try { var_dump(f24(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 26: "; try { var_dump(f24(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 27: "; try { var_dump(f24(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 28: "; try { var_dump(f24(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 29: "; try { var_dump(f24(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 30: "; try { var_dump(f24("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 31: "; try { var_dump(f24("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 32: "; try { var_dump(f24("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 33: "; try { var_dump(f24("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 34: "; try { var_dump(f24(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 35: "; try { var_dump(f24("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 36: "; try { var_dump(f24("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 37: "; try { var_dump(f24("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 38: "; try { var_dump(f24("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 39: "; try { var_dump(f24("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 40: "; try { var_dump(f24("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 41: "; try { var_dump(f24("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 42: "; try { var_dump(f24(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 43: "; try { var_dump(f24("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 44: "; try { var_dump(f24("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 45: "; try { var_dump(f24("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 46: "; try { var_dump(f24("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 47: "; try { var_dump(f24("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 48: "; try { var_dump(f24(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 49: "; try { var_dump(f24("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 50: "; try { var_dump(f24("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 51: "; try { var_dump(f24("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 52: "; try { var_dump(f24("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 53: "; try { var_dump(f24("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 54: "; try { var_dump(f24("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 55: "; try { var_dump(f24("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 56: "; try { var_dump(f24("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 57: "; try { var_dump(f24("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 58: "; try { var_dump(f24("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 59: "; try { var_dump(f24("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 60: "; try { var_dump(f24("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 61: "; try { var_dump(f24("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 62: "; try { var_dump(f24(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 63: "; try { var_dump(f24("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 64: "; try { var_dump(f24("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 65: "; try { var_dump(f24("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 66: "; try { var_dump(f24(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 67: "; try { var_dump(f24("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 68: "; try { var_dump(f24("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 69: "; try { var_dump(f24(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 70: "; try { var_dump(f24("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 71: "; try { var_dump(f24("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 72: "; try { var_dump(f24("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 73: "; try { var_dump(f24("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 74: "; try { var_dump(f24("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 75: "; try { var_dump(f24("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 76: "; try { var_dump(f24("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 77: "; try { var_dump(f24("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 78: "; try { var_dump(f24(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 79: "; try { var_dump(f24(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 80: "; try { var_dump(f24(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 81: "; try { var_dump(f24([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 82: "; try { var_dump(f24([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "24 83: "; try { var_dump(f24(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 0: "; try { var_dump(f25(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 1: "; try { var_dump(f25(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 2: "; try { var_dump(f25(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 3: "; try { var_dump(f25(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 4: "; try { var_dump(f25(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 5: "; try { var_dump(f25(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 6: "; try { var_dump(f25(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 7: "; try { var_dump(f25(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 8: "; try { var_dump(f25(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 9: "; try { var_dump(f25(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 10: "; try { var_dump(f25(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 11: "; try { var_dump(f25(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 12: "; try { var_dump(f25(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 13: "; try { var_dump(f25(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 14: "; try { var_dump(f25(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 15: "; try { var_dump(f25(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 16: "; try { var_dump(f25(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 17: "; try { var_dump(f25(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 18: "; try { var_dump(f25(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 19: "; try { var_dump(f25(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 20: "; try { var_dump(f25(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 21: "; try { var_dump(f25(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 22: "; try { var_dump(f25(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 23: "; try { var_dump(f25(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 24: "; try { var_dump(f25(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 25: "; try { var_dump(f25(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 26: "; try { var_dump(f25(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 27: "; try { var_dump(f25(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 28: "; try { var_dump(f25(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 29: "; try { var_dump(f25(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 30: "; try { var_dump(f25("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 31: "; try { var_dump(f25("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 32: "; try { var_dump(f25("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 33: "; try { var_dump(f25("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 34: "; try { var_dump(f25(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 35: "; try { var_dump(f25("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 36: "; try { var_dump(f25("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 37: "; try { var_dump(f25("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 38: "; try { var_dump(f25("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 39: "; try { var_dump(f25("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 40: "; try { var_dump(f25("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 41: "; try { var_dump(f25("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 42: "; try { var_dump(f25(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 43: "; try { var_dump(f25("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 44: "; try { var_dump(f25("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 45: "; try { var_dump(f25("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 46: "; try { var_dump(f25("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 47: "; try { var_dump(f25("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 48: "; try { var_dump(f25(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 49: "; try { var_dump(f25("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 50: "; try { var_dump(f25("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 51: "; try { var_dump(f25("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 52: "; try { var_dump(f25("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 53: "; try { var_dump(f25("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 54: "; try { var_dump(f25("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 55: "; try { var_dump(f25("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 56: "; try { var_dump(f25("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 57: "; try { var_dump(f25("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 58: "; try { var_dump(f25("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 59: "; try { var_dump(f25("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 60: "; try { var_dump(f25("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 61: "; try { var_dump(f25("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 62: "; try { var_dump(f25(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 63: "; try { var_dump(f25("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 64: "; try { var_dump(f25("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 65: "; try { var_dump(f25("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 66: "; try { var_dump(f25(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 67: "; try { var_dump(f25("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 68: "; try { var_dump(f25("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 69: "; try { var_dump(f25(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 70: "; try { var_dump(f25("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 71: "; try { var_dump(f25("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 72: "; try { var_dump(f25("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 73: "; try { var_dump(f25("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 74: "; try { var_dump(f25("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 75: "; try { var_dump(f25("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 76: "; try { var_dump(f25("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 77: "; try { var_dump(f25("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 78: "; try { var_dump(f25(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 79: "; try { var_dump(f25(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 80: "; try { var_dump(f25(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 81: "; try { var_dump(f25([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 82: "; try { var_dump(f25([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "25 83: "; try { var_dump(f25(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 0: "; try { var_dump(f26(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 1: "; try { var_dump(f26(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 2: "; try { var_dump(f26(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 3: "; try { var_dump(f26(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 4: "; try { var_dump(f26(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 5: "; try { var_dump(f26(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 6: "; try { var_dump(f26(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 7: "; try { var_dump(f26(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 8: "; try { var_dump(f26(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 9: "; try { var_dump(f26(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 10: "; try { var_dump(f26(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 11: "; try { var_dump(f26(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 12: "; try { var_dump(f26(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 13: "; try { var_dump(f26(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 14: "; try { var_dump(f26(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 15: "; try { var_dump(f26(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 16: "; try { var_dump(f26(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 17: "; try { var_dump(f26(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 18: "; try { var_dump(f26(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 19: "; try { var_dump(f26(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 20: "; try { var_dump(f26(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 21: "; try { var_dump(f26(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 22: "; try { var_dump(f26(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 23: "; try { var_dump(f26(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 24: "; try { var_dump(f26(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 25: "; try { var_dump(f26(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 26: "; try { var_dump(f26(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 27: "; try { var_dump(f26(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 28: "; try { var_dump(f26(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 29: "; try { var_dump(f26(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 30: "; try { var_dump(f26("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 31: "; try { var_dump(f26("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 32: "; try { var_dump(f26("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 33: "; try { var_dump(f26("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 34: "; try { var_dump(f26(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 35: "; try { var_dump(f26("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 36: "; try { var_dump(f26("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 37: "; try { var_dump(f26("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 38: "; try { var_dump(f26("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 39: "; try { var_dump(f26("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 40: "; try { var_dump(f26("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 41: "; try { var_dump(f26("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 42: "; try { var_dump(f26(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 43: "; try { var_dump(f26("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 44: "; try { var_dump(f26("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 45: "; try { var_dump(f26("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 46: "; try { var_dump(f26("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 47: "; try { var_dump(f26("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 48: "; try { var_dump(f26(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 49: "; try { var_dump(f26("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 50: "; try { var_dump(f26("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 51: "; try { var_dump(f26("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 52: "; try { var_dump(f26("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 53: "; try { var_dump(f26("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 54: "; try { var_dump(f26("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 55: "; try { var_dump(f26("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 56: "; try { var_dump(f26("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 57: "; try { var_dump(f26("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 58: "; try { var_dump(f26("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 59: "; try { var_dump(f26("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 60: "; try { var_dump(f26("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 61: "; try { var_dump(f26("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 62: "; try { var_dump(f26(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 63: "; try { var_dump(f26("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 64: "; try { var_dump(f26("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 65: "; try { var_dump(f26("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 66: "; try { var_dump(f26(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 67: "; try { var_dump(f26("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 68: "; try { var_dump(f26("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 69: "; try { var_dump(f26(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 70: "; try { var_dump(f26("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 71: "; try { var_dump(f26("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 72: "; try { var_dump(f26("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 73: "; try { var_dump(f26("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 74: "; try { var_dump(f26("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 75: "; try { var_dump(f26("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 76: "; try { var_dump(f26("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 77: "; try { var_dump(f26("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 78: "; try { var_dump(f26(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 79: "; try { var_dump(f26(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 80: "; try { var_dump(f26(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 81: "; try { var_dump(f26([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 82: "; try { var_dump(f26([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "26 83: "; try { var_dump(f26(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 0: "; try { var_dump(f27(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 1: "; try { var_dump(f27(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 2: "; try { var_dump(f27(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 3: "; try { var_dump(f27(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 4: "; try { var_dump(f27(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 5: "; try { var_dump(f27(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 6: "; try { var_dump(f27(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 7: "; try { var_dump(f27(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 8: "; try { var_dump(f27(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 9: "; try { var_dump(f27(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 10: "; try { var_dump(f27(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 11: "; try { var_dump(f27(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 12: "; try { var_dump(f27(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 13: "; try { var_dump(f27(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 14: "; try { var_dump(f27(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 15: "; try { var_dump(f27(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 16: "; try { var_dump(f27(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 17: "; try { var_dump(f27(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 18: "; try { var_dump(f27(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 19: "; try { var_dump(f27(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 20: "; try { var_dump(f27(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 21: "; try { var_dump(f27(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 22: "; try { var_dump(f27(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 23: "; try { var_dump(f27(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 24: "; try { var_dump(f27(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 25: "; try { var_dump(f27(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 26: "; try { var_dump(f27(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 27: "; try { var_dump(f27(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 28: "; try { var_dump(f27(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 29: "; try { var_dump(f27(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 30: "; try { var_dump(f27("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 31: "; try { var_dump(f27("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 32: "; try { var_dump(f27("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 33: "; try { var_dump(f27("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 34: "; try { var_dump(f27(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 35: "; try { var_dump(f27("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 36: "; try { var_dump(f27("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 37: "; try { var_dump(f27("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 38: "; try { var_dump(f27("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 39: "; try { var_dump(f27("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 40: "; try { var_dump(f27("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 41: "; try { var_dump(f27("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 42: "; try { var_dump(f27(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 43: "; try { var_dump(f27("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 44: "; try { var_dump(f27("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 45: "; try { var_dump(f27("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 46: "; try { var_dump(f27("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 47: "; try { var_dump(f27("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 48: "; try { var_dump(f27(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 49: "; try { var_dump(f27("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 50: "; try { var_dump(f27("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 51: "; try { var_dump(f27("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 52: "; try { var_dump(f27("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 53: "; try { var_dump(f27("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 54: "; try { var_dump(f27("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 55: "; try { var_dump(f27("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 56: "; try { var_dump(f27("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 57: "; try { var_dump(f27("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 58: "; try { var_dump(f27("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 59: "; try { var_dump(f27("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 60: "; try { var_dump(f27("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 61: "; try { var_dump(f27("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 62: "; try { var_dump(f27(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 63: "; try { var_dump(f27("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 64: "; try { var_dump(f27("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 65: "; try { var_dump(f27("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 66: "; try { var_dump(f27(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 67: "; try { var_dump(f27("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 68: "; try { var_dump(f27("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 69: "; try { var_dump(f27(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 70: "; try { var_dump(f27("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 71: "; try { var_dump(f27("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 72: "; try { var_dump(f27("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 73: "; try { var_dump(f27("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 74: "; try { var_dump(f27("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 75: "; try { var_dump(f27("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 76: "; try { var_dump(f27("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 77: "; try { var_dump(f27("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 78: "; try { var_dump(f27(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 79: "; try { var_dump(f27(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 80: "; try { var_dump(f27(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 81: "; try { var_dump(f27([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 82: "; try { var_dump(f27([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "27 83: "; try { var_dump(f27(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 0: "; try { var_dump(f28(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 1: "; try { var_dump(f28(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 2: "; try { var_dump(f28(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 3: "; try { var_dump(f28(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 4: "; try { var_dump(f28(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 5: "; try { var_dump(f28(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 6: "; try { var_dump(f28(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 7: "; try { var_dump(f28(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 8: "; try { var_dump(f28(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 9: "; try { var_dump(f28(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 10: "; try { var_dump(f28(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 11: "; try { var_dump(f28(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 12: "; try { var_dump(f28(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 13: "; try { var_dump(f28(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 14: "; try { var_dump(f28(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 15: "; try { var_dump(f28(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 16: "; try { var_dump(f28(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 17: "; try { var_dump(f28(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 18: "; try { var_dump(f28(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 19: "; try { var_dump(f28(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 20: "; try { var_dump(f28(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 21: "; try { var_dump(f28(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 22: "; try { var_dump(f28(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 23: "; try { var_dump(f28(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 24: "; try { var_dump(f28(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 25: "; try { var_dump(f28(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 26: "; try { var_dump(f28(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 27: "; try { var_dump(f28(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 28: "; try { var_dump(f28(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 29: "; try { var_dump(f28(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 30: "; try { var_dump(f28("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 31: "; try { var_dump(f28("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 32: "; try { var_dump(f28("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 33: "; try { var_dump(f28("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 34: "; try { var_dump(f28(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 35: "; try { var_dump(f28("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 36: "; try { var_dump(f28("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 37: "; try { var_dump(f28("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 38: "; try { var_dump(f28("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 39: "; try { var_dump(f28("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 40: "; try { var_dump(f28("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 41: "; try { var_dump(f28("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 42: "; try { var_dump(f28(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 43: "; try { var_dump(f28("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 44: "; try { var_dump(f28("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 45: "; try { var_dump(f28("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 46: "; try { var_dump(f28("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 47: "; try { var_dump(f28("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 48: "; try { var_dump(f28(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 49: "; try { var_dump(f28("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 50: "; try { var_dump(f28("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 51: "; try { var_dump(f28("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 52: "; try { var_dump(f28("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 53: "; try { var_dump(f28("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 54: "; try { var_dump(f28("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 55: "; try { var_dump(f28("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 56: "; try { var_dump(f28("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 57: "; try { var_dump(f28("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 58: "; try { var_dump(f28("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 59: "; try { var_dump(f28("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 60: "; try { var_dump(f28("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 61: "; try { var_dump(f28("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 62: "; try { var_dump(f28(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 63: "; try { var_dump(f28("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 64: "; try { var_dump(f28("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 65: "; try { var_dump(f28("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 66: "; try { var_dump(f28(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 67: "; try { var_dump(f28("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 68: "; try { var_dump(f28("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 69: "; try { var_dump(f28(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 70: "; try { var_dump(f28("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 71: "; try { var_dump(f28("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 72: "; try { var_dump(f28("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 73: "; try { var_dump(f28("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 74: "; try { var_dump(f28("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 75: "; try { var_dump(f28("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 76: "; try { var_dump(f28("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 77: "; try { var_dump(f28("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 78: "; try { var_dump(f28(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 79: "; try { var_dump(f28(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 80: "; try { var_dump(f28(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 81: "; try { var_dump(f28([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 82: "; try { var_dump(f28([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "28 83: "; try { var_dump(f28(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 0: "; try { var_dump(f29(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 1: "; try { var_dump(f29(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 2: "; try { var_dump(f29(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 3: "; try { var_dump(f29(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 4: "; try { var_dump(f29(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 5: "; try { var_dump(f29(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 6: "; try { var_dump(f29(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 7: "; try { var_dump(f29(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 8: "; try { var_dump(f29(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 9: "; try { var_dump(f29(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 10: "; try { var_dump(f29(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 11: "; try { var_dump(f29(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 12: "; try { var_dump(f29(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 13: "; try { var_dump(f29(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 14: "; try { var_dump(f29(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 15: "; try { var_dump(f29(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 16: "; try { var_dump(f29(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 17: "; try { var_dump(f29(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 18: "; try { var_dump(f29(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 19: "; try { var_dump(f29(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 20: "; try { var_dump(f29(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 21: "; try { var_dump(f29(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 22: "; try { var_dump(f29(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 23: "; try { var_dump(f29(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 24: "; try { var_dump(f29(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 25: "; try { var_dump(f29(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 26: "; try { var_dump(f29(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 27: "; try { var_dump(f29(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 28: "; try { var_dump(f29(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 29: "; try { var_dump(f29(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 30: "; try { var_dump(f29("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 31: "; try { var_dump(f29("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 32: "; try { var_dump(f29("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 33: "; try { var_dump(f29("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 34: "; try { var_dump(f29(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 35: "; try { var_dump(f29("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 36: "; try { var_dump(f29("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 37: "; try { var_dump(f29("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 38: "; try { var_dump(f29("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 39: "; try { var_dump(f29("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 40: "; try { var_dump(f29("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 41: "; try { var_dump(f29("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 42: "; try { var_dump(f29(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 43: "; try { var_dump(f29("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 44: "; try { var_dump(f29("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 45: "; try { var_dump(f29("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 46: "; try { var_dump(f29("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 47: "; try { var_dump(f29("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 48: "; try { var_dump(f29(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 49: "; try { var_dump(f29("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 50: "; try { var_dump(f29("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 51: "; try { var_dump(f29("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 52: "; try { var_dump(f29("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 53: "; try { var_dump(f29("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 54: "; try { var_dump(f29("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 55: "; try { var_dump(f29("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 56: "; try { var_dump(f29("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 57: "; try { var_dump(f29("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 58: "; try { var_dump(f29("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 59: "; try { var_dump(f29("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 60: "; try { var_dump(f29("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 61: "; try { var_dump(f29("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 62: "; try { var_dump(f29(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 63: "; try { var_dump(f29("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 64: "; try { var_dump(f29("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 65: "; try { var_dump(f29("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 66: "; try { var_dump(f29(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 67: "; try { var_dump(f29("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 68: "; try { var_dump(f29("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 69: "; try { var_dump(f29(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 70: "; try { var_dump(f29("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 71: "; try { var_dump(f29("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 72: "; try { var_dump(f29("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 73: "; try { var_dump(f29("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 74: "; try { var_dump(f29("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 75: "; try { var_dump(f29("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 76: "; try { var_dump(f29("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 77: "; try { var_dump(f29("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 78: "; try { var_dump(f29(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 79: "; try { var_dump(f29(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 80: "; try { var_dump(f29(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 81: "; try { var_dump(f29([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 82: "; try { var_dump(f29([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "29 83: "; try { var_dump(f29(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 0: "; try { var_dump(f30(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 1: "; try { var_dump(f30(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 2: "; try { var_dump(f30(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 3: "; try { var_dump(f30(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 4: "; try { var_dump(f30(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 5: "; try { var_dump(f30(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 6: "; try { var_dump(f30(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 7: "; try { var_dump(f30(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 8: "; try { var_dump(f30(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 9: "; try { var_dump(f30(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 10: "; try { var_dump(f30(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 11: "; try { var_dump(f30(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 12: "; try { var_dump(f30(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 13: "; try { var_dump(f30(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 14: "; try { var_dump(f30(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 15: "; try { var_dump(f30(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 16: "; try { var_dump(f30(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 17: "; try { var_dump(f30(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 18: "; try { var_dump(f30(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 19: "; try { var_dump(f30(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 20: "; try { var_dump(f30(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 21: "; try { var_dump(f30(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 22: "; try { var_dump(f30(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 23: "; try { var_dump(f30(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 24: "; try { var_dump(f30(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 25: "; try { var_dump(f30(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 26: "; try { var_dump(f30(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 27: "; try { var_dump(f30(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 28: "; try { var_dump(f30(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 29: "; try { var_dump(f30(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 30: "; try { var_dump(f30("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 31: "; try { var_dump(f30("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 32: "; try { var_dump(f30("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 33: "; try { var_dump(f30("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 34: "; try { var_dump(f30(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 35: "; try { var_dump(f30("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 36: "; try { var_dump(f30("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 37: "; try { var_dump(f30("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 38: "; try { var_dump(f30("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 39: "; try { var_dump(f30("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 40: "; try { var_dump(f30("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 41: "; try { var_dump(f30("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 42: "; try { var_dump(f30(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 43: "; try { var_dump(f30("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 44: "; try { var_dump(f30("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 45: "; try { var_dump(f30("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 46: "; try { var_dump(f30("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 47: "; try { var_dump(f30("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 48: "; try { var_dump(f30(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 49: "; try { var_dump(f30("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 50: "; try { var_dump(f30("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 51: "; try { var_dump(f30("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 52: "; try { var_dump(f30("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 53: "; try { var_dump(f30("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 54: "; try { var_dump(f30("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 55: "; try { var_dump(f30("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 56: "; try { var_dump(f30("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 57: "; try { var_dump(f30("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 58: "; try { var_dump(f30("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 59: "; try { var_dump(f30("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 60: "; try { var_dump(f30("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 61: "; try { var_dump(f30("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 62: "; try { var_dump(f30(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 63: "; try { var_dump(f30("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 64: "; try { var_dump(f30("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 65: "; try { var_dump(f30("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 66: "; try { var_dump(f30(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 67: "; try { var_dump(f30("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 68: "; try { var_dump(f30("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 69: "; try { var_dump(f30(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 70: "; try { var_dump(f30("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 71: "; try { var_dump(f30("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 72: "; try { var_dump(f30("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 73: "; try { var_dump(f30("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 74: "; try { var_dump(f30("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 75: "; try { var_dump(f30("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 76: "; try { var_dump(f30("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 77: "; try { var_dump(f30("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 78: "; try { var_dump(f30(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 79: "; try { var_dump(f30(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 80: "; try { var_dump(f30(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 81: "; try { var_dump(f30([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 82: "; try { var_dump(f30([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30 83: "; try { var_dump(f30(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 0: "; try { var_dump(f31(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 1: "; try { var_dump(f31(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 2: "; try { var_dump(f31(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 3: "; try { var_dump(f31(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 4: "; try { var_dump(f31(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 5: "; try { var_dump(f31(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 6: "; try { var_dump(f31(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 7: "; try { var_dump(f31(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 8: "; try { var_dump(f31(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 9: "; try { var_dump(f31(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 10: "; try { var_dump(f31(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 11: "; try { var_dump(f31(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 12: "; try { var_dump(f31(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 13: "; try { var_dump(f31(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 14: "; try { var_dump(f31(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 15: "; try { var_dump(f31(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 16: "; try { var_dump(f31(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 17: "; try { var_dump(f31(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 18: "; try { var_dump(f31(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 19: "; try { var_dump(f31(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 20: "; try { var_dump(f31(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 21: "; try { var_dump(f31(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 22: "; try { var_dump(f31(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 23: "; try { var_dump(f31(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 24: "; try { var_dump(f31(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 25: "; try { var_dump(f31(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 26: "; try { var_dump(f31(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 27: "; try { var_dump(f31(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 28: "; try { var_dump(f31(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 29: "; try { var_dump(f31(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 30: "; try { var_dump(f31("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 31: "; try { var_dump(f31("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 32: "; try { var_dump(f31("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 33: "; try { var_dump(f31("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 34: "; try { var_dump(f31(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 35: "; try { var_dump(f31("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 36: "; try { var_dump(f31("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 37: "; try { var_dump(f31("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 38: "; try { var_dump(f31("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 39: "; try { var_dump(f31("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 40: "; try { var_dump(f31("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 41: "; try { var_dump(f31("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 42: "; try { var_dump(f31(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 43: "; try { var_dump(f31("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 44: "; try { var_dump(f31("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 45: "; try { var_dump(f31("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 46: "; try { var_dump(f31("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 47: "; try { var_dump(f31("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 48: "; try { var_dump(f31(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 49: "; try { var_dump(f31("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 50: "; try { var_dump(f31("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 51: "; try { var_dump(f31("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 52: "; try { var_dump(f31("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 53: "; try { var_dump(f31("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 54: "; try { var_dump(f31("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 55: "; try { var_dump(f31("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 56: "; try { var_dump(f31("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 57: "; try { var_dump(f31("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 58: "; try { var_dump(f31("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 59: "; try { var_dump(f31("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 60: "; try { var_dump(f31("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 61: "; try { var_dump(f31("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 62: "; try { var_dump(f31(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 63: "; try { var_dump(f31("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 64: "; try { var_dump(f31("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 65: "; try { var_dump(f31("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 66: "; try { var_dump(f31(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 67: "; try { var_dump(f31("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 68: "; try { var_dump(f31("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 69: "; try { var_dump(f31(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 70: "; try { var_dump(f31("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 71: "; try { var_dump(f31("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 72: "; try { var_dump(f31("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 73: "; try { var_dump(f31("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 74: "; try { var_dump(f31("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 75: "; try { var_dump(f31("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 76: "; try { var_dump(f31("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 77: "; try { var_dump(f31("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 78: "; try { var_dump(f31(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 79: "; try { var_dump(f31(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 80: "; try { var_dump(f31(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 81: "; try { var_dump(f31([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 82: "; try { var_dump(f31([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "31 83: "; try { var_dump(f31(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 0: "; try { var_dump(f32(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 1: "; try { var_dump(f32(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 2: "; try { var_dump(f32(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 3: "; try { var_dump(f32(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 4: "; try { var_dump(f32(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 5: "; try { var_dump(f32(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 6: "; try { var_dump(f32(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 7: "; try { var_dump(f32(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 8: "; try { var_dump(f32(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 9: "; try { var_dump(f32(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 10: "; try { var_dump(f32(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 11: "; try { var_dump(f32(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 12: "; try { var_dump(f32(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 13: "; try { var_dump(f32(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 14: "; try { var_dump(f32(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 15: "; try { var_dump(f32(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 16: "; try { var_dump(f32(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 17: "; try { var_dump(f32(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 18: "; try { var_dump(f32(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 19: "; try { var_dump(f32(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 20: "; try { var_dump(f32(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 21: "; try { var_dump(f32(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 22: "; try { var_dump(f32(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 23: "; try { var_dump(f32(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 24: "; try { var_dump(f32(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 25: "; try { var_dump(f32(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 26: "; try { var_dump(f32(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 27: "; try { var_dump(f32(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 28: "; try { var_dump(f32(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 29: "; try { var_dump(f32(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 30: "; try { var_dump(f32("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 31: "; try { var_dump(f32("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 32: "; try { var_dump(f32("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 33: "; try { var_dump(f32("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 34: "; try { var_dump(f32(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 35: "; try { var_dump(f32("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 36: "; try { var_dump(f32("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 37: "; try { var_dump(f32("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 38: "; try { var_dump(f32("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 39: "; try { var_dump(f32("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 40: "; try { var_dump(f32("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 41: "; try { var_dump(f32("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 42: "; try { var_dump(f32(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 43: "; try { var_dump(f32("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 44: "; try { var_dump(f32("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 45: "; try { var_dump(f32("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 46: "; try { var_dump(f32("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 47: "; try { var_dump(f32("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 48: "; try { var_dump(f32(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 49: "; try { var_dump(f32("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 50: "; try { var_dump(f32("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 51: "; try { var_dump(f32("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 52: "; try { var_dump(f32("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 53: "; try { var_dump(f32("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 54: "; try { var_dump(f32("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 55: "; try { var_dump(f32("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 56: "; try { var_dump(f32("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 57: "; try { var_dump(f32("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 58: "; try { var_dump(f32("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 59: "; try { var_dump(f32("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 60: "; try { var_dump(f32("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 61: "; try { var_dump(f32("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 62: "; try { var_dump(f32(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 63: "; try { var_dump(f32("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 64: "; try { var_dump(f32("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 65: "; try { var_dump(f32("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 66: "; try { var_dump(f32(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 67: "; try { var_dump(f32("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 68: "; try { var_dump(f32("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 69: "; try { var_dump(f32(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 70: "; try { var_dump(f32("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 71: "; try { var_dump(f32("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 72: "; try { var_dump(f32("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 73: "; try { var_dump(f32("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 74: "; try { var_dump(f32("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 75: "; try { var_dump(f32("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 76: "; try { var_dump(f32("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 77: "; try { var_dump(f32("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 78: "; try { var_dump(f32(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 79: "; try { var_dump(f32(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 80: "; try { var_dump(f32(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 81: "; try { var_dump(f32([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 82: "; try { var_dump(f32([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "32 83: "; try { var_dump(f32(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 0: "; try { var_dump(f33(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 1: "; try { var_dump(f33(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 2: "; try { var_dump(f33(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 3: "; try { var_dump(f33(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 4: "; try { var_dump(f33(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 5: "; try { var_dump(f33(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 6: "; try { var_dump(f33(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 7: "; try { var_dump(f33(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 8: "; try { var_dump(f33(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 9: "; try { var_dump(f33(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 10: "; try { var_dump(f33(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 11: "; try { var_dump(f33(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 12: "; try { var_dump(f33(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 13: "; try { var_dump(f33(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 14: "; try { var_dump(f33(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 15: "; try { var_dump(f33(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 16: "; try { var_dump(f33(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 17: "; try { var_dump(f33(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 18: "; try { var_dump(f33(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 19: "; try { var_dump(f33(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 20: "; try { var_dump(f33(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 21: "; try { var_dump(f33(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 22: "; try { var_dump(f33(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 23: "; try { var_dump(f33(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 24: "; try { var_dump(f33(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 25: "; try { var_dump(f33(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 26: "; try { var_dump(f33(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 27: "; try { var_dump(f33(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 28: "; try { var_dump(f33(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 29: "; try { var_dump(f33(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 30: "; try { var_dump(f33("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 31: "; try { var_dump(f33("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 32: "; try { var_dump(f33("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 33: "; try { var_dump(f33("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 34: "; try { var_dump(f33(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 35: "; try { var_dump(f33("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 36: "; try { var_dump(f33("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 37: "; try { var_dump(f33("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 38: "; try { var_dump(f33("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 39: "; try { var_dump(f33("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 40: "; try { var_dump(f33("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 41: "; try { var_dump(f33("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 42: "; try { var_dump(f33(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 43: "; try { var_dump(f33("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 44: "; try { var_dump(f33("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 45: "; try { var_dump(f33("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 46: "; try { var_dump(f33("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 47: "; try { var_dump(f33("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 48: "; try { var_dump(f33(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 49: "; try { var_dump(f33("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 50: "; try { var_dump(f33("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 51: "; try { var_dump(f33("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 52: "; try { var_dump(f33("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 53: "; try { var_dump(f33("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 54: "; try { var_dump(f33("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 55: "; try { var_dump(f33("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 56: "; try { var_dump(f33("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 57: "; try { var_dump(f33("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 58: "; try { var_dump(f33("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 59: "; try { var_dump(f33("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 60: "; try { var_dump(f33("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 61: "; try { var_dump(f33("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 62: "; try { var_dump(f33(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 63: "; try { var_dump(f33("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 64: "; try { var_dump(f33("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 65: "; try { var_dump(f33("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 66: "; try { var_dump(f33(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 67: "; try { var_dump(f33("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 68: "; try { var_dump(f33("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 69: "; try { var_dump(f33(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 70: "; try { var_dump(f33("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 71: "; try { var_dump(f33("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 72: "; try { var_dump(f33("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 73: "; try { var_dump(f33("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 74: "; try { var_dump(f33("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 75: "; try { var_dump(f33("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 76: "; try { var_dump(f33("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 77: "; try { var_dump(f33("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 78: "; try { var_dump(f33(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 79: "; try { var_dump(f33(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 80: "; try { var_dump(f33(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 81: "; try { var_dump(f33([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 82: "; try { var_dump(f33([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "33 83: "; try { var_dump(f33(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 0: "; try { var_dump(f34(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 1: "; try { var_dump(f34(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 2: "; try { var_dump(f34(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 3: "; try { var_dump(f34(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 4: "; try { var_dump(f34(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 5: "; try { var_dump(f34(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 6: "; try { var_dump(f34(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 7: "; try { var_dump(f34(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 8: "; try { var_dump(f34(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 9: "; try { var_dump(f34(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 10: "; try { var_dump(f34(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 11: "; try { var_dump(f34(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 12: "; try { var_dump(f34(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 13: "; try { var_dump(f34(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 14: "; try { var_dump(f34(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 15: "; try { var_dump(f34(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 16: "; try { var_dump(f34(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 17: "; try { var_dump(f34(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 18: "; try { var_dump(f34(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 19: "; try { var_dump(f34(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 20: "; try { var_dump(f34(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 21: "; try { var_dump(f34(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 22: "; try { var_dump(f34(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 23: "; try { var_dump(f34(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 24: "; try { var_dump(f34(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 25: "; try { var_dump(f34(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 26: "; try { var_dump(f34(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 27: "; try { var_dump(f34(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 28: "; try { var_dump(f34(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 29: "; try { var_dump(f34(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 30: "; try { var_dump(f34("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 31: "; try { var_dump(f34("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 32: "; try { var_dump(f34("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 33: "; try { var_dump(f34("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 34: "; try { var_dump(f34(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 35: "; try { var_dump(f34("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 36: "; try { var_dump(f34("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 37: "; try { var_dump(f34("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 38: "; try { var_dump(f34("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 39: "; try { var_dump(f34("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 40: "; try { var_dump(f34("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 41: "; try { var_dump(f34("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 42: "; try { var_dump(f34(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 43: "; try { var_dump(f34("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 44: "; try { var_dump(f34("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 45: "; try { var_dump(f34("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 46: "; try { var_dump(f34("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 47: "; try { var_dump(f34("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 48: "; try { var_dump(f34(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 49: "; try { var_dump(f34("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 50: "; try { var_dump(f34("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 51: "; try { var_dump(f34("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 52: "; try { var_dump(f34("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 53: "; try { var_dump(f34("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 54: "; try { var_dump(f34("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 55: "; try { var_dump(f34("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 56: "; try { var_dump(f34("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 57: "; try { var_dump(f34("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 58: "; try { var_dump(f34("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 59: "; try { var_dump(f34("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 60: "; try { var_dump(f34("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 61: "; try { var_dump(f34("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 62: "; try { var_dump(f34(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 63: "; try { var_dump(f34("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 64: "; try { var_dump(f34("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 65: "; try { var_dump(f34("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 66: "; try { var_dump(f34(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 67: "; try { var_dump(f34("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 68: "; try { var_dump(f34("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 69: "; try { var_dump(f34(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 70: "; try { var_dump(f34("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 71: "; try { var_dump(f34("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 72: "; try { var_dump(f34("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 73: "; try { var_dump(f34("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 74: "; try { var_dump(f34("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 75: "; try { var_dump(f34("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 76: "; try { var_dump(f34("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 77: "; try { var_dump(f34("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 78: "; try { var_dump(f34(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 79: "; try { var_dump(f34(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 80: "; try { var_dump(f34(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 81: "; try { var_dump(f34([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 82: "; try { var_dump(f34([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "34 83: "; try { var_dump(f34(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 0: "; try { var_dump(f35(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 1: "; try { var_dump(f35(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 2: "; try { var_dump(f35(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 3: "; try { var_dump(f35(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 4: "; try { var_dump(f35(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 5: "; try { var_dump(f35(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 6: "; try { var_dump(f35(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 7: "; try { var_dump(f35(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 8: "; try { var_dump(f35(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 9: "; try { var_dump(f35(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 10: "; try { var_dump(f35(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 11: "; try { var_dump(f35(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 12: "; try { var_dump(f35(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 13: "; try { var_dump(f35(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 14: "; try { var_dump(f35(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 15: "; try { var_dump(f35(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 16: "; try { var_dump(f35(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 17: "; try { var_dump(f35(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 18: "; try { var_dump(f35(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 19: "; try { var_dump(f35(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 20: "; try { var_dump(f35(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 21: "; try { var_dump(f35(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 22: "; try { var_dump(f35(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 23: "; try { var_dump(f35(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 24: "; try { var_dump(f35(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 25: "; try { var_dump(f35(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 26: "; try { var_dump(f35(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 27: "; try { var_dump(f35(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 28: "; try { var_dump(f35(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 29: "; try { var_dump(f35(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 30: "; try { var_dump(f35("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 31: "; try { var_dump(f35("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 32: "; try { var_dump(f35("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 33: "; try { var_dump(f35("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 34: "; try { var_dump(f35(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 35: "; try { var_dump(f35("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 36: "; try { var_dump(f35("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 37: "; try { var_dump(f35("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 38: "; try { var_dump(f35("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 39: "; try { var_dump(f35("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 40: "; try { var_dump(f35("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 41: "; try { var_dump(f35("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 42: "; try { var_dump(f35(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 43: "; try { var_dump(f35("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 44: "; try { var_dump(f35("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 45: "; try { var_dump(f35("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 46: "; try { var_dump(f35("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 47: "; try { var_dump(f35("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 48: "; try { var_dump(f35(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 49: "; try { var_dump(f35("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 50: "; try { var_dump(f35("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 51: "; try { var_dump(f35("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 52: "; try { var_dump(f35("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 53: "; try { var_dump(f35("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 54: "; try { var_dump(f35("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 55: "; try { var_dump(f35("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 56: "; try { var_dump(f35("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 57: "; try { var_dump(f35("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 58: "; try { var_dump(f35("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 59: "; try { var_dump(f35("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 60: "; try { var_dump(f35("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 61: "; try { var_dump(f35("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 62: "; try { var_dump(f35(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 63: "; try { var_dump(f35("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 64: "; try { var_dump(f35("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 65: "; try { var_dump(f35("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 66: "; try { var_dump(f35(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 67: "; try { var_dump(f35("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 68: "; try { var_dump(f35("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 69: "; try { var_dump(f35(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 70: "; try { var_dump(f35("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 71: "; try { var_dump(f35("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 72: "; try { var_dump(f35("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 73: "; try { var_dump(f35("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 74: "; try { var_dump(f35("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 75: "; try { var_dump(f35("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 76: "; try { var_dump(f35("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 77: "; try { var_dump(f35("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 78: "; try { var_dump(f35(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 79: "; try { var_dump(f35(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 80: "; try { var_dump(f35(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 81: "; try { var_dump(f35([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 82: "; try { var_dump(f35([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35 83: "; try { var_dump(f35(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 0: "; try { var_dump(f36(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 1: "; try { var_dump(f36(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 2: "; try { var_dump(f36(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 3: "; try { var_dump(f36(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 4: "; try { var_dump(f36(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 5: "; try { var_dump(f36(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 6: "; try { var_dump(f36(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 7: "; try { var_dump(f36(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 8: "; try { var_dump(f36(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 9: "; try { var_dump(f36(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 10: "; try { var_dump(f36(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 11: "; try { var_dump(f36(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 12: "; try { var_dump(f36(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 13: "; try { var_dump(f36(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 14: "; try { var_dump(f36(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 15: "; try { var_dump(f36(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 16: "; try { var_dump(f36(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 17: "; try { var_dump(f36(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 18: "; try { var_dump(f36(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 19: "; try { var_dump(f36(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 20: "; try { var_dump(f36(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 21: "; try { var_dump(f36(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 22: "; try { var_dump(f36(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 23: "; try { var_dump(f36(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 24: "; try { var_dump(f36(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 25: "; try { var_dump(f36(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 26: "; try { var_dump(f36(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 27: "; try { var_dump(f36(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 28: "; try { var_dump(f36(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 29: "; try { var_dump(f36(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 30: "; try { var_dump(f36("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 31: "; try { var_dump(f36("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 32: "; try { var_dump(f36("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 33: "; try { var_dump(f36("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 34: "; try { var_dump(f36(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 35: "; try { var_dump(f36("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 36: "; try { var_dump(f36("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 37: "; try { var_dump(f36("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 38: "; try { var_dump(f36("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 39: "; try { var_dump(f36("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 40: "; try { var_dump(f36("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 41: "; try { var_dump(f36("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 42: "; try { var_dump(f36(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 43: "; try { var_dump(f36("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 44: "; try { var_dump(f36("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 45: "; try { var_dump(f36("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 46: "; try { var_dump(f36("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 47: "; try { var_dump(f36("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 48: "; try { var_dump(f36(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 49: "; try { var_dump(f36("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 50: "; try { var_dump(f36("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 51: "; try { var_dump(f36("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 52: "; try { var_dump(f36("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 53: "; try { var_dump(f36("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 54: "; try { var_dump(f36("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 55: "; try { var_dump(f36("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 56: "; try { var_dump(f36("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 57: "; try { var_dump(f36("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 58: "; try { var_dump(f36("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 59: "; try { var_dump(f36("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 60: "; try { var_dump(f36("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 61: "; try { var_dump(f36("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 62: "; try { var_dump(f36(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 63: "; try { var_dump(f36("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 64: "; try { var_dump(f36("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 65: "; try { var_dump(f36("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 66: "; try { var_dump(f36(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 67: "; try { var_dump(f36("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 68: "; try { var_dump(f36("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 69: "; try { var_dump(f36(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 70: "; try { var_dump(f36("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 71: "; try { var_dump(f36("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 72: "; try { var_dump(f36("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 73: "; try { var_dump(f36("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 74: "; try { var_dump(f36("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 75: "; try { var_dump(f36("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 76: "; try { var_dump(f36("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 77: "; try { var_dump(f36("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 78: "; try { var_dump(f36(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 79: "; try { var_dump(f36(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 80: "; try { var_dump(f36(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 81: "; try { var_dump(f36([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 82: "; try { var_dump(f36([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "36 83: "; try { var_dump(f36(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 0: "; try { var_dump(f37(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 1: "; try { var_dump(f37(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 2: "; try { var_dump(f37(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 3: "; try { var_dump(f37(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 4: "; try { var_dump(f37(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 5: "; try { var_dump(f37(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 6: "; try { var_dump(f37(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 7: "; try { var_dump(f37(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 8: "; try { var_dump(f37(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 9: "; try { var_dump(f37(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 10: "; try { var_dump(f37(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 11: "; try { var_dump(f37(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 12: "; try { var_dump(f37(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 13: "; try { var_dump(f37(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 14: "; try { var_dump(f37(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 15: "; try { var_dump(f37(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 16: "; try { var_dump(f37(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 17: "; try { var_dump(f37(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 18: "; try { var_dump(f37(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 19: "; try { var_dump(f37(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 20: "; try { var_dump(f37(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 21: "; try { var_dump(f37(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 22: "; try { var_dump(f37(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 23: "; try { var_dump(f37(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 24: "; try { var_dump(f37(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 25: "; try { var_dump(f37(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 26: "; try { var_dump(f37(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 27: "; try { var_dump(f37(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 28: "; try { var_dump(f37(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 29: "; try { var_dump(f37(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 30: "; try { var_dump(f37("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 31: "; try { var_dump(f37("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 32: "; try { var_dump(f37("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 33: "; try { var_dump(f37("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 34: "; try { var_dump(f37(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 35: "; try { var_dump(f37("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 36: "; try { var_dump(f37("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 37: "; try { var_dump(f37("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 38: "; try { var_dump(f37("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 39: "; try { var_dump(f37("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 40: "; try { var_dump(f37("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 41: "; try { var_dump(f37("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 42: "; try { var_dump(f37(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 43: "; try { var_dump(f37("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 44: "; try { var_dump(f37("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 45: "; try { var_dump(f37("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 46: "; try { var_dump(f37("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 47: "; try { var_dump(f37("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 48: "; try { var_dump(f37(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 49: "; try { var_dump(f37("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 50: "; try { var_dump(f37("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 51: "; try { var_dump(f37("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 52: "; try { var_dump(f37("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 53: "; try { var_dump(f37("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 54: "; try { var_dump(f37("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 55: "; try { var_dump(f37("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 56: "; try { var_dump(f37("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 57: "; try { var_dump(f37("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 58: "; try { var_dump(f37("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 59: "; try { var_dump(f37("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 60: "; try { var_dump(f37("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 61: "; try { var_dump(f37("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 62: "; try { var_dump(f37(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 63: "; try { var_dump(f37("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 64: "; try { var_dump(f37("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 65: "; try { var_dump(f37("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 66: "; try { var_dump(f37(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 67: "; try { var_dump(f37("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 68: "; try { var_dump(f37("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 69: "; try { var_dump(f37(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 70: "; try { var_dump(f37("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 71: "; try { var_dump(f37("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 72: "; try { var_dump(f37("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 73: "; try { var_dump(f37("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 74: "; try { var_dump(f37("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 75: "; try { var_dump(f37("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 76: "; try { var_dump(f37("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 77: "; try { var_dump(f37("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 78: "; try { var_dump(f37(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 79: "; try { var_dump(f37(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 80: "; try { var_dump(f37(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 81: "; try { var_dump(f37([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 82: "; try { var_dump(f37([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "37 83: "; try { var_dump(f37(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 0: "; try { var_dump(f38(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 1: "; try { var_dump(f38(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 2: "; try { var_dump(f38(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 3: "; try { var_dump(f38(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 4: "; try { var_dump(f38(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 5: "; try { var_dump(f38(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 6: "; try { var_dump(f38(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 7: "; try { var_dump(f38(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 8: "; try { var_dump(f38(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 9: "; try { var_dump(f38(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 10: "; try { var_dump(f38(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 11: "; try { var_dump(f38(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 12: "; try { var_dump(f38(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 13: "; try { var_dump(f38(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 14: "; try { var_dump(f38(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 15: "; try { var_dump(f38(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 16: "; try { var_dump(f38(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 17: "; try { var_dump(f38(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 18: "; try { var_dump(f38(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 19: "; try { var_dump(f38(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 20: "; try { var_dump(f38(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 21: "; try { var_dump(f38(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 22: "; try { var_dump(f38(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 23: "; try { var_dump(f38(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 24: "; try { var_dump(f38(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 25: "; try { var_dump(f38(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 26: "; try { var_dump(f38(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 27: "; try { var_dump(f38(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 28: "; try { var_dump(f38(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 29: "; try { var_dump(f38(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 30: "; try { var_dump(f38("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 31: "; try { var_dump(f38("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 32: "; try { var_dump(f38("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 33: "; try { var_dump(f38("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 34: "; try { var_dump(f38(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 35: "; try { var_dump(f38("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 36: "; try { var_dump(f38("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 37: "; try { var_dump(f38("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 38: "; try { var_dump(f38("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 39: "; try { var_dump(f38("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 40: "; try { var_dump(f38("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 41: "; try { var_dump(f38("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 42: "; try { var_dump(f38(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 43: "; try { var_dump(f38("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 44: "; try { var_dump(f38("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 45: "; try { var_dump(f38("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 46: "; try { var_dump(f38("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 47: "; try { var_dump(f38("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 48: "; try { var_dump(f38(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 49: "; try { var_dump(f38("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 50: "; try { var_dump(f38("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 51: "; try { var_dump(f38("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 52: "; try { var_dump(f38("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 53: "; try { var_dump(f38("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 54: "; try { var_dump(f38("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 55: "; try { var_dump(f38("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 56: "; try { var_dump(f38("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 57: "; try { var_dump(f38("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 58: "; try { var_dump(f38("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 59: "; try { var_dump(f38("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 60: "; try { var_dump(f38("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 61: "; try { var_dump(f38("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 62: "; try { var_dump(f38(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 63: "; try { var_dump(f38("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 64: "; try { var_dump(f38("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 65: "; try { var_dump(f38("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 66: "; try { var_dump(f38(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 67: "; try { var_dump(f38("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 68: "; try { var_dump(f38("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 69: "; try { var_dump(f38(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 70: "; try { var_dump(f38("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 71: "; try { var_dump(f38("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 72: "; try { var_dump(f38("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 73: "; try { var_dump(f38("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 74: "; try { var_dump(f38("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 75: "; try { var_dump(f38("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 76: "; try { var_dump(f38("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 77: "; try { var_dump(f38("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 78: "; try { var_dump(f38(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 79: "; try { var_dump(f38(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 80: "; try { var_dump(f38(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 81: "; try { var_dump(f38([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 82: "; try { var_dump(f38([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "38 83: "; try { var_dump(f38(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 0: "; try { var_dump(f39(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 1: "; try { var_dump(f39(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 2: "; try { var_dump(f39(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 3: "; try { var_dump(f39(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 4: "; try { var_dump(f39(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 5: "; try { var_dump(f39(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 6: "; try { var_dump(f39(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 7: "; try { var_dump(f39(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 8: "; try { var_dump(f39(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 9: "; try { var_dump(f39(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 10: "; try { var_dump(f39(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 11: "; try { var_dump(f39(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 12: "; try { var_dump(f39(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 13: "; try { var_dump(f39(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 14: "; try { var_dump(f39(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 15: "; try { var_dump(f39(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 16: "; try { var_dump(f39(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 17: "; try { var_dump(f39(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 18: "; try { var_dump(f39(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 19: "; try { var_dump(f39(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 20: "; try { var_dump(f39(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 21: "; try { var_dump(f39(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 22: "; try { var_dump(f39(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 23: "; try { var_dump(f39(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 24: "; try { var_dump(f39(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 25: "; try { var_dump(f39(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 26: "; try { var_dump(f39(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 27: "; try { var_dump(f39(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 28: "; try { var_dump(f39(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 29: "; try { var_dump(f39(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 30: "; try { var_dump(f39("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 31: "; try { var_dump(f39("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 32: "; try { var_dump(f39("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 33: "; try { var_dump(f39("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 34: "; try { var_dump(f39(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 35: "; try { var_dump(f39("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 36: "; try { var_dump(f39("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 37: "; try { var_dump(f39("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 38: "; try { var_dump(f39("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 39: "; try { var_dump(f39("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 40: "; try { var_dump(f39("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 41: "; try { var_dump(f39("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 42: "; try { var_dump(f39(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 43: "; try { var_dump(f39("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 44: "; try { var_dump(f39("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 45: "; try { var_dump(f39("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 46: "; try { var_dump(f39("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 47: "; try { var_dump(f39("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 48: "; try { var_dump(f39(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 49: "; try { var_dump(f39("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 50: "; try { var_dump(f39("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 51: "; try { var_dump(f39("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 52: "; try { var_dump(f39("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 53: "; try { var_dump(f39("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 54: "; try { var_dump(f39("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 55: "; try { var_dump(f39("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 56: "; try { var_dump(f39("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 57: "; try { var_dump(f39("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 58: "; try { var_dump(f39("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 59: "; try { var_dump(f39("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 60: "; try { var_dump(f39("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 61: "; try { var_dump(f39("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 62: "; try { var_dump(f39(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 63: "; try { var_dump(f39("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 64: "; try { var_dump(f39("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 65: "; try { var_dump(f39("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 66: "; try { var_dump(f39(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 67: "; try { var_dump(f39("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 68: "; try { var_dump(f39("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 69: "; try { var_dump(f39(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 70: "; try { var_dump(f39("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 71: "; try { var_dump(f39("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 72: "; try { var_dump(f39("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 73: "; try { var_dump(f39("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 74: "; try { var_dump(f39("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 75: "; try { var_dump(f39("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 76: "; try { var_dump(f39("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 77: "; try { var_dump(f39("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 78: "; try { var_dump(f39(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 79: "; try { var_dump(f39(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 80: "; try { var_dump(f39(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 81: "; try { var_dump(f39([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 82: "; try { var_dump(f39([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "39 83: "; try { var_dump(f39(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 0: "; try { var_dump(f40(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 1: "; try { var_dump(f40(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 2: "; try { var_dump(f40(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 3: "; try { var_dump(f40(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 4: "; try { var_dump(f40(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 5: "; try { var_dump(f40(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 6: "; try { var_dump(f40(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 7: "; try { var_dump(f40(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 8: "; try { var_dump(f40(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 9: "; try { var_dump(f40(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 10: "; try { var_dump(f40(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 11: "; try { var_dump(f40(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 12: "; try { var_dump(f40(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 13: "; try { var_dump(f40(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 14: "; try { var_dump(f40(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 15: "; try { var_dump(f40(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 16: "; try { var_dump(f40(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 17: "; try { var_dump(f40(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 18: "; try { var_dump(f40(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 19: "; try { var_dump(f40(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 20: "; try { var_dump(f40(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 21: "; try { var_dump(f40(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 22: "; try { var_dump(f40(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 23: "; try { var_dump(f40(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 24: "; try { var_dump(f40(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 25: "; try { var_dump(f40(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 26: "; try { var_dump(f40(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 27: "; try { var_dump(f40(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 28: "; try { var_dump(f40(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 29: "; try { var_dump(f40(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 30: "; try { var_dump(f40("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 31: "; try { var_dump(f40("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 32: "; try { var_dump(f40("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 33: "; try { var_dump(f40("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 34: "; try { var_dump(f40(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 35: "; try { var_dump(f40("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 36: "; try { var_dump(f40("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 37: "; try { var_dump(f40("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 38: "; try { var_dump(f40("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 39: "; try { var_dump(f40("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 40: "; try { var_dump(f40("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 41: "; try { var_dump(f40("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 42: "; try { var_dump(f40(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 43: "; try { var_dump(f40("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 44: "; try { var_dump(f40("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 45: "; try { var_dump(f40("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 46: "; try { var_dump(f40("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 47: "; try { var_dump(f40("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 48: "; try { var_dump(f40(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 49: "; try { var_dump(f40("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 50: "; try { var_dump(f40("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 51: "; try { var_dump(f40("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 52: "; try { var_dump(f40("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 53: "; try { var_dump(f40("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 54: "; try { var_dump(f40("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 55: "; try { var_dump(f40("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 56: "; try { var_dump(f40("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 57: "; try { var_dump(f40("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 58: "; try { var_dump(f40("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 59: "; try { var_dump(f40("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 60: "; try { var_dump(f40("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 61: "; try { var_dump(f40("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 62: "; try { var_dump(f40(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 63: "; try { var_dump(f40("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 64: "; try { var_dump(f40("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 65: "; try { var_dump(f40("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 66: "; try { var_dump(f40(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 67: "; try { var_dump(f40("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 68: "; try { var_dump(f40("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 69: "; try { var_dump(f40(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 70: "; try { var_dump(f40("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 71: "; try { var_dump(f40("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 72: "; try { var_dump(f40("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 73: "; try { var_dump(f40("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 74: "; try { var_dump(f40("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 75: "; try { var_dump(f40("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 76: "; try { var_dump(f40("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 77: "; try { var_dump(f40("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 78: "; try { var_dump(f40(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 79: "; try { var_dump(f40(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 80: "; try { var_dump(f40(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 81: "; try { var_dump(f40([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 82: "; try { var_dump(f40([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "40 83: "; try { var_dump(f40(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 0: "; try { var_dump(f41(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 1: "; try { var_dump(f41(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 2: "; try { var_dump(f41(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 3: "; try { var_dump(f41(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 4: "; try { var_dump(f41(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 5: "; try { var_dump(f41(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 6: "; try { var_dump(f41(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 7: "; try { var_dump(f41(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 8: "; try { var_dump(f41(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 9: "; try { var_dump(f41(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 10: "; try { var_dump(f41(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 11: "; try { var_dump(f41(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 12: "; try { var_dump(f41(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 13: "; try { var_dump(f41(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 14: "; try { var_dump(f41(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 15: "; try { var_dump(f41(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 16: "; try { var_dump(f41(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 17: "; try { var_dump(f41(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 18: "; try { var_dump(f41(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 19: "; try { var_dump(f41(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 20: "; try { var_dump(f41(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 21: "; try { var_dump(f41(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 22: "; try { var_dump(f41(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 23: "; try { var_dump(f41(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 24: "; try { var_dump(f41(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 25: "; try { var_dump(f41(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 26: "; try { var_dump(f41(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 27: "; try { var_dump(f41(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 28: "; try { var_dump(f41(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 29: "; try { var_dump(f41(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 30: "; try { var_dump(f41("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 31: "; try { var_dump(f41("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 32: "; try { var_dump(f41("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 33: "; try { var_dump(f41("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 34: "; try { var_dump(f41(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 35: "; try { var_dump(f41("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 36: "; try { var_dump(f41("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 37: "; try { var_dump(f41("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 38: "; try { var_dump(f41("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 39: "; try { var_dump(f41("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 40: "; try { var_dump(f41("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 41: "; try { var_dump(f41("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 42: "; try { var_dump(f41(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 43: "; try { var_dump(f41("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 44: "; try { var_dump(f41("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 45: "; try { var_dump(f41("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 46: "; try { var_dump(f41("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 47: "; try { var_dump(f41("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 48: "; try { var_dump(f41(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 49: "; try { var_dump(f41("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 50: "; try { var_dump(f41("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 51: "; try { var_dump(f41("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 52: "; try { var_dump(f41("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 53: "; try { var_dump(f41("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 54: "; try { var_dump(f41("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 55: "; try { var_dump(f41("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 56: "; try { var_dump(f41("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 57: "; try { var_dump(f41("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 58: "; try { var_dump(f41("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 59: "; try { var_dump(f41("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 60: "; try { var_dump(f41("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 61: "; try { var_dump(f41("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 62: "; try { var_dump(f41(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 63: "; try { var_dump(f41("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 64: "; try { var_dump(f41("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 65: "; try { var_dump(f41("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 66: "; try { var_dump(f41(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 67: "; try { var_dump(f41("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 68: "; try { var_dump(f41("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 69: "; try { var_dump(f41(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 70: "; try { var_dump(f41("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 71: "; try { var_dump(f41("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 72: "; try { var_dump(f41("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 73: "; try { var_dump(f41("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 74: "; try { var_dump(f41("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 75: "; try { var_dump(f41("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 76: "; try { var_dump(f41("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 77: "; try { var_dump(f41("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 78: "; try { var_dump(f41(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 79: "; try { var_dump(f41(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 80: "; try { var_dump(f41(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 81: "; try { var_dump(f41([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 82: "; try { var_dump(f41([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "41 83: "; try { var_dump(f41(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 0: "; try { var_dump(f42(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 1: "; try { var_dump(f42(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 2: "; try { var_dump(f42(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 3: "; try { var_dump(f42(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 4: "; try { var_dump(f42(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 5: "; try { var_dump(f42(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 6: "; try { var_dump(f42(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 7: "; try { var_dump(f42(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 8: "; try { var_dump(f42(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 9: "; try { var_dump(f42(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 10: "; try { var_dump(f42(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 11: "; try { var_dump(f42(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 12: "; try { var_dump(f42(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 13: "; try { var_dump(f42(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 14: "; try { var_dump(f42(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 15: "; try { var_dump(f42(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 16: "; try { var_dump(f42(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 17: "; try { var_dump(f42(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 18: "; try { var_dump(f42(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 19: "; try { var_dump(f42(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 20: "; try { var_dump(f42(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 21: "; try { var_dump(f42(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 22: "; try { var_dump(f42(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 23: "; try { var_dump(f42(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 24: "; try { var_dump(f42(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 25: "; try { var_dump(f42(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 26: "; try { var_dump(f42(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 27: "; try { var_dump(f42(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 28: "; try { var_dump(f42(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 29: "; try { var_dump(f42(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 30: "; try { var_dump(f42("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 31: "; try { var_dump(f42("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 32: "; try { var_dump(f42("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 33: "; try { var_dump(f42("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 34: "; try { var_dump(f42(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 35: "; try { var_dump(f42("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 36: "; try { var_dump(f42("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 37: "; try { var_dump(f42("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 38: "; try { var_dump(f42("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 39: "; try { var_dump(f42("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 40: "; try { var_dump(f42("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 41: "; try { var_dump(f42("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 42: "; try { var_dump(f42(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 43: "; try { var_dump(f42("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 44: "; try { var_dump(f42("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 45: "; try { var_dump(f42("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 46: "; try { var_dump(f42("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 47: "; try { var_dump(f42("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 48: "; try { var_dump(f42(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 49: "; try { var_dump(f42("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 50: "; try { var_dump(f42("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 51: "; try { var_dump(f42("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 52: "; try { var_dump(f42("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 53: "; try { var_dump(f42("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 54: "; try { var_dump(f42("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 55: "; try { var_dump(f42("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 56: "; try { var_dump(f42("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 57: "; try { var_dump(f42("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 58: "; try { var_dump(f42("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 59: "; try { var_dump(f42("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 60: "; try { var_dump(f42("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 61: "; try { var_dump(f42("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 62: "; try { var_dump(f42(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 63: "; try { var_dump(f42("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 64: "; try { var_dump(f42("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 65: "; try { var_dump(f42("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 66: "; try { var_dump(f42(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 67: "; try { var_dump(f42("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 68: "; try { var_dump(f42("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 69: "; try { var_dump(f42(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 70: "; try { var_dump(f42("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 71: "; try { var_dump(f42("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 72: "; try { var_dump(f42("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 73: "; try { var_dump(f42("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 74: "; try { var_dump(f42("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 75: "; try { var_dump(f42("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 76: "; try { var_dump(f42("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 77: "; try { var_dump(f42("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 78: "; try { var_dump(f42(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 79: "; try { var_dump(f42(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 80: "; try { var_dump(f42(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 81: "; try { var_dump(f42([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 82: "; try { var_dump(f42([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "42 83: "; try { var_dump(f42(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 0: "; try { var_dump(f43(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 1: "; try { var_dump(f43(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 2: "; try { var_dump(f43(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 3: "; try { var_dump(f43(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 4: "; try { var_dump(f43(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 5: "; try { var_dump(f43(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 6: "; try { var_dump(f43(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 7: "; try { var_dump(f43(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 8: "; try { var_dump(f43(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 9: "; try { var_dump(f43(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 10: "; try { var_dump(f43(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 11: "; try { var_dump(f43(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 12: "; try { var_dump(f43(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 13: "; try { var_dump(f43(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 14: "; try { var_dump(f43(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 15: "; try { var_dump(f43(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 16: "; try { var_dump(f43(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 17: "; try { var_dump(f43(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 18: "; try { var_dump(f43(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 19: "; try { var_dump(f43(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 20: "; try { var_dump(f43(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 21: "; try { var_dump(f43(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 22: "; try { var_dump(f43(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 23: "; try { var_dump(f43(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 24: "; try { var_dump(f43(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 25: "; try { var_dump(f43(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 26: "; try { var_dump(f43(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 27: "; try { var_dump(f43(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 28: "; try { var_dump(f43(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 29: "; try { var_dump(f43(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 30: "; try { var_dump(f43("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 31: "; try { var_dump(f43("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 32: "; try { var_dump(f43("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 33: "; try { var_dump(f43("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 34: "; try { var_dump(f43(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 35: "; try { var_dump(f43("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 36: "; try { var_dump(f43("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 37: "; try { var_dump(f43("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 38: "; try { var_dump(f43("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 39: "; try { var_dump(f43("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 40: "; try { var_dump(f43("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 41: "; try { var_dump(f43("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 42: "; try { var_dump(f43(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 43: "; try { var_dump(f43("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 44: "; try { var_dump(f43("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 45: "; try { var_dump(f43("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 46: "; try { var_dump(f43("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 47: "; try { var_dump(f43("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 48: "; try { var_dump(f43(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 49: "; try { var_dump(f43("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 50: "; try { var_dump(f43("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 51: "; try { var_dump(f43("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 52: "; try { var_dump(f43("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 53: "; try { var_dump(f43("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 54: "; try { var_dump(f43("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 55: "; try { var_dump(f43("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 56: "; try { var_dump(f43("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 57: "; try { var_dump(f43("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 58: "; try { var_dump(f43("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 59: "; try { var_dump(f43("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 60: "; try { var_dump(f43("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 61: "; try { var_dump(f43("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 62: "; try { var_dump(f43(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 63: "; try { var_dump(f43("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 64: "; try { var_dump(f43("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 65: "; try { var_dump(f43("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 66: "; try { var_dump(f43(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 67: "; try { var_dump(f43("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 68: "; try { var_dump(f43("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 69: "; try { var_dump(f43(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 70: "; try { var_dump(f43("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 71: "; try { var_dump(f43("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 72: "; try { var_dump(f43("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 73: "; try { var_dump(f43("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 74: "; try { var_dump(f43("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 75: "; try { var_dump(f43("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 76: "; try { var_dump(f43("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 77: "; try { var_dump(f43("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 78: "; try { var_dump(f43(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 79: "; try { var_dump(f43(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 80: "; try { var_dump(f43(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 81: "; try { var_dump(f43([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 82: "; try { var_dump(f43([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "43 83: "; try { var_dump(f43(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 0: "; try { var_dump(f44(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 1: "; try { var_dump(f44(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 2: "; try { var_dump(f44(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 3: "; try { var_dump(f44(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 4: "; try { var_dump(f44(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 5: "; try { var_dump(f44(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 6: "; try { var_dump(f44(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 7: "; try { var_dump(f44(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 8: "; try { var_dump(f44(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 9: "; try { var_dump(f44(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 10: "; try { var_dump(f44(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 11: "; try { var_dump(f44(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 12: "; try { var_dump(f44(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 13: "; try { var_dump(f44(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 14: "; try { var_dump(f44(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 15: "; try { var_dump(f44(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 16: "; try { var_dump(f44(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 17: "; try { var_dump(f44(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 18: "; try { var_dump(f44(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 19: "; try { var_dump(f44(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 20: "; try { var_dump(f44(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 21: "; try { var_dump(f44(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 22: "; try { var_dump(f44(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 23: "; try { var_dump(f44(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 24: "; try { var_dump(f44(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 25: "; try { var_dump(f44(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 26: "; try { var_dump(f44(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 27: "; try { var_dump(f44(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 28: "; try { var_dump(f44(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 29: "; try { var_dump(f44(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 30: "; try { var_dump(f44("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 31: "; try { var_dump(f44("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 32: "; try { var_dump(f44("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 33: "; try { var_dump(f44("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 34: "; try { var_dump(f44(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 35: "; try { var_dump(f44("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 36: "; try { var_dump(f44("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 37: "; try { var_dump(f44("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 38: "; try { var_dump(f44("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 39: "; try { var_dump(f44("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 40: "; try { var_dump(f44("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 41: "; try { var_dump(f44("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 42: "; try { var_dump(f44(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 43: "; try { var_dump(f44("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 44: "; try { var_dump(f44("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 45: "; try { var_dump(f44("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 46: "; try { var_dump(f44("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 47: "; try { var_dump(f44("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 48: "; try { var_dump(f44(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 49: "; try { var_dump(f44("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 50: "; try { var_dump(f44("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 51: "; try { var_dump(f44("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 52: "; try { var_dump(f44("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 53: "; try { var_dump(f44("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 54: "; try { var_dump(f44("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 55: "; try { var_dump(f44("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 56: "; try { var_dump(f44("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 57: "; try { var_dump(f44("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 58: "; try { var_dump(f44("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 59: "; try { var_dump(f44("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 60: "; try { var_dump(f44("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 61: "; try { var_dump(f44("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 62: "; try { var_dump(f44(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 63: "; try { var_dump(f44("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 64: "; try { var_dump(f44("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 65: "; try { var_dump(f44("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 66: "; try { var_dump(f44(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 67: "; try { var_dump(f44("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 68: "; try { var_dump(f44("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 69: "; try { var_dump(f44(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 70: "; try { var_dump(f44("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 71: "; try { var_dump(f44("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 72: "; try { var_dump(f44("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 73: "; try { var_dump(f44("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 74: "; try { var_dump(f44("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 75: "; try { var_dump(f44("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 76: "; try { var_dump(f44("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 77: "; try { var_dump(f44("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 78: "; try { var_dump(f44(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 79: "; try { var_dump(f44(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 80: "; try { var_dump(f44(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 81: "; try { var_dump(f44([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 82: "; try { var_dump(f44([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "44 83: "; try { var_dump(f44(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 0: "; try { var_dump(f45(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 1: "; try { var_dump(f45(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 2: "; try { var_dump(f45(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 3: "; try { var_dump(f45(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 4: "; try { var_dump(f45(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 5: "; try { var_dump(f45(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 6: "; try { var_dump(f45(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 7: "; try { var_dump(f45(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 8: "; try { var_dump(f45(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 9: "; try { var_dump(f45(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 10: "; try { var_dump(f45(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 11: "; try { var_dump(f45(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 12: "; try { var_dump(f45(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 13: "; try { var_dump(f45(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 14: "; try { var_dump(f45(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 15: "; try { var_dump(f45(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 16: "; try { var_dump(f45(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 17: "; try { var_dump(f45(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 18: "; try { var_dump(f45(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 19: "; try { var_dump(f45(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 20: "; try { var_dump(f45(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 21: "; try { var_dump(f45(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 22: "; try { var_dump(f45(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 23: "; try { var_dump(f45(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 24: "; try { var_dump(f45(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 25: "; try { var_dump(f45(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 26: "; try { var_dump(f45(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 27: "; try { var_dump(f45(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 28: "; try { var_dump(f45(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 29: "; try { var_dump(f45(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 30: "; try { var_dump(f45("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 31: "; try { var_dump(f45("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 32: "; try { var_dump(f45("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 33: "; try { var_dump(f45("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 34: "; try { var_dump(f45(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 35: "; try { var_dump(f45("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 36: "; try { var_dump(f45("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 37: "; try { var_dump(f45("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 38: "; try { var_dump(f45("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 39: "; try { var_dump(f45("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 40: "; try { var_dump(f45("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 41: "; try { var_dump(f45("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 42: "; try { var_dump(f45(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 43: "; try { var_dump(f45("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 44: "; try { var_dump(f45("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 45: "; try { var_dump(f45("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 46: "; try { var_dump(f45("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 47: "; try { var_dump(f45("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 48: "; try { var_dump(f45(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 49: "; try { var_dump(f45("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 50: "; try { var_dump(f45("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 51: "; try { var_dump(f45("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 52: "; try { var_dump(f45("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 53: "; try { var_dump(f45("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 54: "; try { var_dump(f45("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 55: "; try { var_dump(f45("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 56: "; try { var_dump(f45("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 57: "; try { var_dump(f45("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 58: "; try { var_dump(f45("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 59: "; try { var_dump(f45("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 60: "; try { var_dump(f45("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 61: "; try { var_dump(f45("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 62: "; try { var_dump(f45(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 63: "; try { var_dump(f45("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 64: "; try { var_dump(f45("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 65: "; try { var_dump(f45("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 66: "; try { var_dump(f45(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 67: "; try { var_dump(f45("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 68: "; try { var_dump(f45("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 69: "; try { var_dump(f45(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 70: "; try { var_dump(f45("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 71: "; try { var_dump(f45("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 72: "; try { var_dump(f45("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 73: "; try { var_dump(f45("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 74: "; try { var_dump(f45("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 75: "; try { var_dump(f45("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 76: "; try { var_dump(f45("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 77: "; try { var_dump(f45("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 78: "; try { var_dump(f45(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 79: "; try { var_dump(f45(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 80: "; try { var_dump(f45(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 81: "; try { var_dump(f45([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 82: "; try { var_dump(f45([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "45 83: "; try { var_dump(f45(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 0: "; try { var_dump(f46(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 1: "; try { var_dump(f46(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 2: "; try { var_dump(f46(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 3: "; try { var_dump(f46(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 4: "; try { var_dump(f46(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 5: "; try { var_dump(f46(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 6: "; try { var_dump(f46(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 7: "; try { var_dump(f46(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 8: "; try { var_dump(f46(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 9: "; try { var_dump(f46(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 10: "; try { var_dump(f46(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 11: "; try { var_dump(f46(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 12: "; try { var_dump(f46(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 13: "; try { var_dump(f46(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 14: "; try { var_dump(f46(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 15: "; try { var_dump(f46(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 16: "; try { var_dump(f46(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 17: "; try { var_dump(f46(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 18: "; try { var_dump(f46(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 19: "; try { var_dump(f46(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 20: "; try { var_dump(f46(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 21: "; try { var_dump(f46(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 22: "; try { var_dump(f46(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 23: "; try { var_dump(f46(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 24: "; try { var_dump(f46(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 25: "; try { var_dump(f46(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 26: "; try { var_dump(f46(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 27: "; try { var_dump(f46(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 28: "; try { var_dump(f46(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 29: "; try { var_dump(f46(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 30: "; try { var_dump(f46("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 31: "; try { var_dump(f46("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 32: "; try { var_dump(f46("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 33: "; try { var_dump(f46("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 34: "; try { var_dump(f46(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 35: "; try { var_dump(f46("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 36: "; try { var_dump(f46("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 37: "; try { var_dump(f46("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 38: "; try { var_dump(f46("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 39: "; try { var_dump(f46("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 40: "; try { var_dump(f46("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 41: "; try { var_dump(f46("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 42: "; try { var_dump(f46(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 43: "; try { var_dump(f46("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 44: "; try { var_dump(f46("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 45: "; try { var_dump(f46("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 46: "; try { var_dump(f46("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 47: "; try { var_dump(f46("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 48: "; try { var_dump(f46(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 49: "; try { var_dump(f46("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 50: "; try { var_dump(f46("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 51: "; try { var_dump(f46("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 52: "; try { var_dump(f46("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 53: "; try { var_dump(f46("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 54: "; try { var_dump(f46("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 55: "; try { var_dump(f46("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 56: "; try { var_dump(f46("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 57: "; try { var_dump(f46("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 58: "; try { var_dump(f46("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 59: "; try { var_dump(f46("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 60: "; try { var_dump(f46("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 61: "; try { var_dump(f46("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 62: "; try { var_dump(f46(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 63: "; try { var_dump(f46("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 64: "; try { var_dump(f46("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 65: "; try { var_dump(f46("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 66: "; try { var_dump(f46(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 67: "; try { var_dump(f46("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 68: "; try { var_dump(f46("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 69: "; try { var_dump(f46(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 70: "; try { var_dump(f46("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 71: "; try { var_dump(f46("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 72: "; try { var_dump(f46("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 73: "; try { var_dump(f46("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 74: "; try { var_dump(f46("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 75: "; try { var_dump(f46("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 76: "; try { var_dump(f46("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 77: "; try { var_dump(f46("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 78: "; try { var_dump(f46(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 79: "; try { var_dump(f46(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 80: "; try { var_dump(f46(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 81: "; try { var_dump(f46([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 82: "; try { var_dump(f46([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "46 83: "; try { var_dump(f46(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 0: "; try { var_dump(f47(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 1: "; try { var_dump(f47(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 2: "; try { var_dump(f47(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 3: "; try { var_dump(f47(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 4: "; try { var_dump(f47(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 5: "; try { var_dump(f47(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 6: "; try { var_dump(f47(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 7: "; try { var_dump(f47(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 8: "; try { var_dump(f47(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 9: "; try { var_dump(f47(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 10: "; try { var_dump(f47(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 11: "; try { var_dump(f47(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 12: "; try { var_dump(f47(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 13: "; try { var_dump(f47(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 14: "; try { var_dump(f47(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 15: "; try { var_dump(f47(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 16: "; try { var_dump(f47(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 17: "; try { var_dump(f47(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 18: "; try { var_dump(f47(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 19: "; try { var_dump(f47(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 20: "; try { var_dump(f47(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 21: "; try { var_dump(f47(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 22: "; try { var_dump(f47(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 23: "; try { var_dump(f47(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 24: "; try { var_dump(f47(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 25: "; try { var_dump(f47(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 26: "; try { var_dump(f47(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 27: "; try { var_dump(f47(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 28: "; try { var_dump(f47(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 29: "; try { var_dump(f47(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 30: "; try { var_dump(f47("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 31: "; try { var_dump(f47("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 32: "; try { var_dump(f47("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 33: "; try { var_dump(f47("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 34: "; try { var_dump(f47(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 35: "; try { var_dump(f47("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 36: "; try { var_dump(f47("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 37: "; try { var_dump(f47("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 38: "; try { var_dump(f47("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 39: "; try { var_dump(f47("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 40: "; try { var_dump(f47("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 41: "; try { var_dump(f47("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 42: "; try { var_dump(f47(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 43: "; try { var_dump(f47("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 44: "; try { var_dump(f47("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 45: "; try { var_dump(f47("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 46: "; try { var_dump(f47("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 47: "; try { var_dump(f47("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 48: "; try { var_dump(f47(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 49: "; try { var_dump(f47("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 50: "; try { var_dump(f47("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 51: "; try { var_dump(f47("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 52: "; try { var_dump(f47("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 53: "; try { var_dump(f47("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 54: "; try { var_dump(f47("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 55: "; try { var_dump(f47("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 56: "; try { var_dump(f47("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 57: "; try { var_dump(f47("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 58: "; try { var_dump(f47("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 59: "; try { var_dump(f47("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 60: "; try { var_dump(f47("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 61: "; try { var_dump(f47("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 62: "; try { var_dump(f47(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 63: "; try { var_dump(f47("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 64: "; try { var_dump(f47("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 65: "; try { var_dump(f47("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 66: "; try { var_dump(f47(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 67: "; try { var_dump(f47("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 68: "; try { var_dump(f47("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 69: "; try { var_dump(f47(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 70: "; try { var_dump(f47("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 71: "; try { var_dump(f47("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 72: "; try { var_dump(f47("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 73: "; try { var_dump(f47("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 74: "; try { var_dump(f47("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 75: "; try { var_dump(f47("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 76: "; try { var_dump(f47("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 77: "; try { var_dump(f47("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 78: "; try { var_dump(f47(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 79: "; try { var_dump(f47(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 80: "; try { var_dump(f47(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 81: "; try { var_dump(f47([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 82: "; try { var_dump(f47([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "47 83: "; try { var_dump(f47(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 0: "; try { var_dump(f48(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 1: "; try { var_dump(f48(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 2: "; try { var_dump(f48(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 3: "; try { var_dump(f48(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 4: "; try { var_dump(f48(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 5: "; try { var_dump(f48(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 6: "; try { var_dump(f48(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 7: "; try { var_dump(f48(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 8: "; try { var_dump(f48(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 9: "; try { var_dump(f48(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 10: "; try { var_dump(f48(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 11: "; try { var_dump(f48(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 12: "; try { var_dump(f48(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 13: "; try { var_dump(f48(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 14: "; try { var_dump(f48(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 15: "; try { var_dump(f48(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 16: "; try { var_dump(f48(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 17: "; try { var_dump(f48(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 18: "; try { var_dump(f48(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 19: "; try { var_dump(f48(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 20: "; try { var_dump(f48(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 21: "; try { var_dump(f48(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 22: "; try { var_dump(f48(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 23: "; try { var_dump(f48(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 24: "; try { var_dump(f48(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 25: "; try { var_dump(f48(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 26: "; try { var_dump(f48(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 27: "; try { var_dump(f48(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 28: "; try { var_dump(f48(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 29: "; try { var_dump(f48(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 30: "; try { var_dump(f48("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 31: "; try { var_dump(f48("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 32: "; try { var_dump(f48("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 33: "; try { var_dump(f48("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 34: "; try { var_dump(f48(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 35: "; try { var_dump(f48("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 36: "; try { var_dump(f48("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 37: "; try { var_dump(f48("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 38: "; try { var_dump(f48("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 39: "; try { var_dump(f48("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 40: "; try { var_dump(f48("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 41: "; try { var_dump(f48("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 42: "; try { var_dump(f48(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 43: "; try { var_dump(f48("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 44: "; try { var_dump(f48("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 45: "; try { var_dump(f48("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 46: "; try { var_dump(f48("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 47: "; try { var_dump(f48("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 48: "; try { var_dump(f48(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 49: "; try { var_dump(f48("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 50: "; try { var_dump(f48("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 51: "; try { var_dump(f48("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 52: "; try { var_dump(f48("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 53: "; try { var_dump(f48("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 54: "; try { var_dump(f48("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 55: "; try { var_dump(f48("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 56: "; try { var_dump(f48("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 57: "; try { var_dump(f48("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 58: "; try { var_dump(f48("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 59: "; try { var_dump(f48("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 60: "; try { var_dump(f48("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 61: "; try { var_dump(f48("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 62: "; try { var_dump(f48(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 63: "; try { var_dump(f48("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 64: "; try { var_dump(f48("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 65: "; try { var_dump(f48("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 66: "; try { var_dump(f48(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 67: "; try { var_dump(f48("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 68: "; try { var_dump(f48("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 69: "; try { var_dump(f48(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 70: "; try { var_dump(f48("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 71: "; try { var_dump(f48("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 72: "; try { var_dump(f48("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 73: "; try { var_dump(f48("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 74: "; try { var_dump(f48("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 75: "; try { var_dump(f48("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 76: "; try { var_dump(f48("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 77: "; try { var_dump(f48("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 78: "; try { var_dump(f48(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 79: "; try { var_dump(f48(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 80: "; try { var_dump(f48(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 81: "; try { var_dump(f48([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 82: "; try { var_dump(f48([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "48 83: "; try { var_dump(f48(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 0: "; try { var_dump(f49(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 1: "; try { var_dump(f49(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 2: "; try { var_dump(f49(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 3: "; try { var_dump(f49(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 4: "; try { var_dump(f49(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 5: "; try { var_dump(f49(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 6: "; try { var_dump(f49(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 7: "; try { var_dump(f49(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 8: "; try { var_dump(f49(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 9: "; try { var_dump(f49(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 10: "; try { var_dump(f49(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 11: "; try { var_dump(f49(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 12: "; try { var_dump(f49(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 13: "; try { var_dump(f49(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 14: "; try { var_dump(f49(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 15: "; try { var_dump(f49(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 16: "; try { var_dump(f49(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 17: "; try { var_dump(f49(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 18: "; try { var_dump(f49(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 19: "; try { var_dump(f49(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 20: "; try { var_dump(f49(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 21: "; try { var_dump(f49(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 22: "; try { var_dump(f49(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 23: "; try { var_dump(f49(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 24: "; try { var_dump(f49(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 25: "; try { var_dump(f49(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 26: "; try { var_dump(f49(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 27: "; try { var_dump(f49(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 28: "; try { var_dump(f49(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 29: "; try { var_dump(f49(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 30: "; try { var_dump(f49("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 31: "; try { var_dump(f49("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 32: "; try { var_dump(f49("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 33: "; try { var_dump(f49("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 34: "; try { var_dump(f49(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 35: "; try { var_dump(f49("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 36: "; try { var_dump(f49("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 37: "; try { var_dump(f49("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 38: "; try { var_dump(f49("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 39: "; try { var_dump(f49("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 40: "; try { var_dump(f49("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 41: "; try { var_dump(f49("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 42: "; try { var_dump(f49(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 43: "; try { var_dump(f49("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 44: "; try { var_dump(f49("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 45: "; try { var_dump(f49("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 46: "; try { var_dump(f49("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 47: "; try { var_dump(f49("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 48: "; try { var_dump(f49(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 49: "; try { var_dump(f49("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 50: "; try { var_dump(f49("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 51: "; try { var_dump(f49("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 52: "; try { var_dump(f49("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 53: "; try { var_dump(f49("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 54: "; try { var_dump(f49("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 55: "; try { var_dump(f49("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 56: "; try { var_dump(f49("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 57: "; try { var_dump(f49("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 58: "; try { var_dump(f49("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 59: "; try { var_dump(f49("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 60: "; try { var_dump(f49("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 61: "; try { var_dump(f49("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 62: "; try { var_dump(f49(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 63: "; try { var_dump(f49("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 64: "; try { var_dump(f49("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 65: "; try { var_dump(f49("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 66: "; try { var_dump(f49(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 67: "; try { var_dump(f49("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 68: "; try { var_dump(f49("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 69: "; try { var_dump(f49(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 70: "; try { var_dump(f49("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 71: "; try { var_dump(f49("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 72: "; try { var_dump(f49("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 73: "; try { var_dump(f49("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 74: "; try { var_dump(f49("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 75: "; try { var_dump(f49("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 76: "; try { var_dump(f49("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 77: "; try { var_dump(f49("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 78: "; try { var_dump(f49(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 79: "; try { var_dump(f49(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 80: "; try { var_dump(f49(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 81: "; try { var_dump(f49([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 82: "; try { var_dump(f49([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "49 83: "; try { var_dump(f49(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 0: "; try { var_dump(f50(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 1: "; try { var_dump(f50(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 2: "; try { var_dump(f50(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 3: "; try { var_dump(f50(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 4: "; try { var_dump(f50(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 5: "; try { var_dump(f50(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 6: "; try { var_dump(f50(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 7: "; try { var_dump(f50(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 8: "; try { var_dump(f50(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 9: "; try { var_dump(f50(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 10: "; try { var_dump(f50(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 11: "; try { var_dump(f50(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 12: "; try { var_dump(f50(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 13: "; try { var_dump(f50(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 14: "; try { var_dump(f50(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 15: "; try { var_dump(f50(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 16: "; try { var_dump(f50(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 17: "; try { var_dump(f50(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 18: "; try { var_dump(f50(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 19: "; try { var_dump(f50(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 20: "; try { var_dump(f50(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 21: "; try { var_dump(f50(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 22: "; try { var_dump(f50(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 23: "; try { var_dump(f50(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 24: "; try { var_dump(f50(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 25: "; try { var_dump(f50(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 26: "; try { var_dump(f50(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 27: "; try { var_dump(f50(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 28: "; try { var_dump(f50(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 29: "; try { var_dump(f50(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 30: "; try { var_dump(f50("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 31: "; try { var_dump(f50("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 32: "; try { var_dump(f50("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 33: "; try { var_dump(f50("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 34: "; try { var_dump(f50(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 35: "; try { var_dump(f50("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 36: "; try { var_dump(f50("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 37: "; try { var_dump(f50("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 38: "; try { var_dump(f50("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 39: "; try { var_dump(f50("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 40: "; try { var_dump(f50("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 41: "; try { var_dump(f50("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 42: "; try { var_dump(f50(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 43: "; try { var_dump(f50("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 44: "; try { var_dump(f50("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 45: "; try { var_dump(f50("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 46: "; try { var_dump(f50("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 47: "; try { var_dump(f50("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 48: "; try { var_dump(f50(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 49: "; try { var_dump(f50("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 50: "; try { var_dump(f50("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 51: "; try { var_dump(f50("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 52: "; try { var_dump(f50("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 53: "; try { var_dump(f50("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 54: "; try { var_dump(f50("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 55: "; try { var_dump(f50("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 56: "; try { var_dump(f50("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 57: "; try { var_dump(f50("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 58: "; try { var_dump(f50("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 59: "; try { var_dump(f50("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 60: "; try { var_dump(f50("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 61: "; try { var_dump(f50("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 62: "; try { var_dump(f50(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 63: "; try { var_dump(f50("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 64: "; try { var_dump(f50("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 65: "; try { var_dump(f50("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 66: "; try { var_dump(f50(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 67: "; try { var_dump(f50("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 68: "; try { var_dump(f50("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 69: "; try { var_dump(f50(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 70: "; try { var_dump(f50("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 71: "; try { var_dump(f50("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 72: "; try { var_dump(f50("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 73: "; try { var_dump(f50("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 74: "; try { var_dump(f50("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 75: "; try { var_dump(f50("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 76: "; try { var_dump(f50("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 77: "; try { var_dump(f50("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 78: "; try { var_dump(f50(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 79: "; try { var_dump(f50(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 80: "; try { var_dump(f50(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 81: "; try { var_dump(f50([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 82: "; try { var_dump(f50([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "50 83: "; try { var_dump(f50(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 0: "; try { var_dump(f51(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 1: "; try { var_dump(f51(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 2: "; try { var_dump(f51(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 3: "; try { var_dump(f51(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 4: "; try { var_dump(f51(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 5: "; try { var_dump(f51(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 6: "; try { var_dump(f51(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 7: "; try { var_dump(f51(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 8: "; try { var_dump(f51(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 9: "; try { var_dump(f51(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 10: "; try { var_dump(f51(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 11: "; try { var_dump(f51(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 12: "; try { var_dump(f51(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 13: "; try { var_dump(f51(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 14: "; try { var_dump(f51(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 15: "; try { var_dump(f51(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 16: "; try { var_dump(f51(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 17: "; try { var_dump(f51(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 18: "; try { var_dump(f51(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 19: "; try { var_dump(f51(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 20: "; try { var_dump(f51(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 21: "; try { var_dump(f51(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 22: "; try { var_dump(f51(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 23: "; try { var_dump(f51(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 24: "; try { var_dump(f51(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 25: "; try { var_dump(f51(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 26: "; try { var_dump(f51(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 27: "; try { var_dump(f51(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 28: "; try { var_dump(f51(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 29: "; try { var_dump(f51(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 30: "; try { var_dump(f51("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 31: "; try { var_dump(f51("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 32: "; try { var_dump(f51("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 33: "; try { var_dump(f51("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 34: "; try { var_dump(f51(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 35: "; try { var_dump(f51("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 36: "; try { var_dump(f51("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 37: "; try { var_dump(f51("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 38: "; try { var_dump(f51("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 39: "; try { var_dump(f51("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 40: "; try { var_dump(f51("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 41: "; try { var_dump(f51("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 42: "; try { var_dump(f51(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 43: "; try { var_dump(f51("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 44: "; try { var_dump(f51("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 45: "; try { var_dump(f51("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 46: "; try { var_dump(f51("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 47: "; try { var_dump(f51("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 48: "; try { var_dump(f51(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 49: "; try { var_dump(f51("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 50: "; try { var_dump(f51("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 51: "; try { var_dump(f51("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 52: "; try { var_dump(f51("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 53: "; try { var_dump(f51("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 54: "; try { var_dump(f51("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 55: "; try { var_dump(f51("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 56: "; try { var_dump(f51("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 57: "; try { var_dump(f51("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 58: "; try { var_dump(f51("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 59: "; try { var_dump(f51("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 60: "; try { var_dump(f51("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 61: "; try { var_dump(f51("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 62: "; try { var_dump(f51(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 63: "; try { var_dump(f51("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 64: "; try { var_dump(f51("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 65: "; try { var_dump(f51("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 66: "; try { var_dump(f51(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 67: "; try { var_dump(f51("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 68: "; try { var_dump(f51("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 69: "; try { var_dump(f51(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 70: "; try { var_dump(f51("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 71: "; try { var_dump(f51("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 72: "; try { var_dump(f51("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 73: "; try { var_dump(f51("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 74: "; try { var_dump(f51("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 75: "; try { var_dump(f51("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 76: "; try { var_dump(f51("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 77: "; try { var_dump(f51("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 78: "; try { var_dump(f51(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 79: "; try { var_dump(f51(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 80: "; try { var_dump(f51(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 81: "; try { var_dump(f51([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 82: "; try { var_dump(f51([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "51 83: "; try { var_dump(f51(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 0: "; try { var_dump(f52(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 1: "; try { var_dump(f52(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 2: "; try { var_dump(f52(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 3: "; try { var_dump(f52(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 4: "; try { var_dump(f52(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 5: "; try { var_dump(f52(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 6: "; try { var_dump(f52(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 7: "; try { var_dump(f52(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 8: "; try { var_dump(f52(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 9: "; try { var_dump(f52(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 10: "; try { var_dump(f52(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 11: "; try { var_dump(f52(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 12: "; try { var_dump(f52(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 13: "; try { var_dump(f52(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 14: "; try { var_dump(f52(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 15: "; try { var_dump(f52(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 16: "; try { var_dump(f52(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 17: "; try { var_dump(f52(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 18: "; try { var_dump(f52(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 19: "; try { var_dump(f52(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 20: "; try { var_dump(f52(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 21: "; try { var_dump(f52(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 22: "; try { var_dump(f52(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 23: "; try { var_dump(f52(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 24: "; try { var_dump(f52(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 25: "; try { var_dump(f52(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 26: "; try { var_dump(f52(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 27: "; try { var_dump(f52(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 28: "; try { var_dump(f52(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 29: "; try { var_dump(f52(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 30: "; try { var_dump(f52("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 31: "; try { var_dump(f52("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 32: "; try { var_dump(f52("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 33: "; try { var_dump(f52("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 34: "; try { var_dump(f52(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 35: "; try { var_dump(f52("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 36: "; try { var_dump(f52("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 37: "; try { var_dump(f52("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 38: "; try { var_dump(f52("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 39: "; try { var_dump(f52("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 40: "; try { var_dump(f52("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 41: "; try { var_dump(f52("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 42: "; try { var_dump(f52(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 43: "; try { var_dump(f52("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 44: "; try { var_dump(f52("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 45: "; try { var_dump(f52("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 46: "; try { var_dump(f52("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 47: "; try { var_dump(f52("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 48: "; try { var_dump(f52(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 49: "; try { var_dump(f52("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 50: "; try { var_dump(f52("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 51: "; try { var_dump(f52("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 52: "; try { var_dump(f52("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 53: "; try { var_dump(f52("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 54: "; try { var_dump(f52("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 55: "; try { var_dump(f52("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 56: "; try { var_dump(f52("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 57: "; try { var_dump(f52("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 58: "; try { var_dump(f52("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 59: "; try { var_dump(f52("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 60: "; try { var_dump(f52("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 61: "; try { var_dump(f52("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 62: "; try { var_dump(f52(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 63: "; try { var_dump(f52("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 64: "; try { var_dump(f52("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 65: "; try { var_dump(f52("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 66: "; try { var_dump(f52(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 67: "; try { var_dump(f52("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 68: "; try { var_dump(f52("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 69: "; try { var_dump(f52(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 70: "; try { var_dump(f52("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 71: "; try { var_dump(f52("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 72: "; try { var_dump(f52("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 73: "; try { var_dump(f52("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 74: "; try { var_dump(f52("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 75: "; try { var_dump(f52("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 76: "; try { var_dump(f52("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 77: "; try { var_dump(f52("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 78: "; try { var_dump(f52(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 79: "; try { var_dump(f52(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 80: "; try { var_dump(f52(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 81: "; try { var_dump(f52([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 82: "; try { var_dump(f52([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "52 83: "; try { var_dump(f52(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 0: "; try { var_dump(f53(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 1: "; try { var_dump(f53(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 2: "; try { var_dump(f53(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 3: "; try { var_dump(f53(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 4: "; try { var_dump(f53(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 5: "; try { var_dump(f53(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 6: "; try { var_dump(f53(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 7: "; try { var_dump(f53(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 8: "; try { var_dump(f53(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 9: "; try { var_dump(f53(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 10: "; try { var_dump(f53(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 11: "; try { var_dump(f53(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 12: "; try { var_dump(f53(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 13: "; try { var_dump(f53(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 14: "; try { var_dump(f53(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 15: "; try { var_dump(f53(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 16: "; try { var_dump(f53(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 17: "; try { var_dump(f53(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 18: "; try { var_dump(f53(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 19: "; try { var_dump(f53(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 20: "; try { var_dump(f53(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 21: "; try { var_dump(f53(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 22: "; try { var_dump(f53(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 23: "; try { var_dump(f53(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 24: "; try { var_dump(f53(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 25: "; try { var_dump(f53(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 26: "; try { var_dump(f53(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 27: "; try { var_dump(f53(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 28: "; try { var_dump(f53(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 29: "; try { var_dump(f53(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 30: "; try { var_dump(f53("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 31: "; try { var_dump(f53("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 32: "; try { var_dump(f53("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 33: "; try { var_dump(f53("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 34: "; try { var_dump(f53(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 35: "; try { var_dump(f53("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 36: "; try { var_dump(f53("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 37: "; try { var_dump(f53("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 38: "; try { var_dump(f53("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 39: "; try { var_dump(f53("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 40: "; try { var_dump(f53("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 41: "; try { var_dump(f53("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 42: "; try { var_dump(f53(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 43: "; try { var_dump(f53("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 44: "; try { var_dump(f53("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 45: "; try { var_dump(f53("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 46: "; try { var_dump(f53("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 47: "; try { var_dump(f53("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 48: "; try { var_dump(f53(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 49: "; try { var_dump(f53("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 50: "; try { var_dump(f53("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 51: "; try { var_dump(f53("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 52: "; try { var_dump(f53("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 53: "; try { var_dump(f53("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 54: "; try { var_dump(f53("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 55: "; try { var_dump(f53("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 56: "; try { var_dump(f53("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 57: "; try { var_dump(f53("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 58: "; try { var_dump(f53("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 59: "; try { var_dump(f53("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 60: "; try { var_dump(f53("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 61: "; try { var_dump(f53("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 62: "; try { var_dump(f53(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 63: "; try { var_dump(f53("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 64: "; try { var_dump(f53("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 65: "; try { var_dump(f53("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 66: "; try { var_dump(f53(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 67: "; try { var_dump(f53("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 68: "; try { var_dump(f53("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 69: "; try { var_dump(f53(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 70: "; try { var_dump(f53("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 71: "; try { var_dump(f53("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 72: "; try { var_dump(f53("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 73: "; try { var_dump(f53("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 74: "; try { var_dump(f53("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 75: "; try { var_dump(f53("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 76: "; try { var_dump(f53("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 77: "; try { var_dump(f53("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 78: "; try { var_dump(f53(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 79: "; try { var_dump(f53(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 80: "; try { var_dump(f53(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 81: "; try { var_dump(f53([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 82: "; try { var_dump(f53([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "53 83: "; try { var_dump(f53(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 0: "; try { var_dump(f54(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 1: "; try { var_dump(f54(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 2: "; try { var_dump(f54(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 3: "; try { var_dump(f54(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 4: "; try { var_dump(f54(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 5: "; try { var_dump(f54(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 6: "; try { var_dump(f54(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 7: "; try { var_dump(f54(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 8: "; try { var_dump(f54(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 9: "; try { var_dump(f54(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 10: "; try { var_dump(f54(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 11: "; try { var_dump(f54(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 12: "; try { var_dump(f54(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 13: "; try { var_dump(f54(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 14: "; try { var_dump(f54(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 15: "; try { var_dump(f54(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 16: "; try { var_dump(f54(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 17: "; try { var_dump(f54(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 18: "; try { var_dump(f54(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 19: "; try { var_dump(f54(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 20: "; try { var_dump(f54(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 21: "; try { var_dump(f54(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 22: "; try { var_dump(f54(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 23: "; try { var_dump(f54(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 24: "; try { var_dump(f54(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 25: "; try { var_dump(f54(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 26: "; try { var_dump(f54(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 27: "; try { var_dump(f54(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 28: "; try { var_dump(f54(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 29: "; try { var_dump(f54(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 30: "; try { var_dump(f54("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 31: "; try { var_dump(f54("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 32: "; try { var_dump(f54("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 33: "; try { var_dump(f54("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 34: "; try { var_dump(f54(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 35: "; try { var_dump(f54("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 36: "; try { var_dump(f54("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 37: "; try { var_dump(f54("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 38: "; try { var_dump(f54("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 39: "; try { var_dump(f54("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 40: "; try { var_dump(f54("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 41: "; try { var_dump(f54("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 42: "; try { var_dump(f54(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 43: "; try { var_dump(f54("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 44: "; try { var_dump(f54("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 45: "; try { var_dump(f54("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 46: "; try { var_dump(f54("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 47: "; try { var_dump(f54("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 48: "; try { var_dump(f54(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 49: "; try { var_dump(f54("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 50: "; try { var_dump(f54("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 51: "; try { var_dump(f54("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 52: "; try { var_dump(f54("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 53: "; try { var_dump(f54("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 54: "; try { var_dump(f54("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 55: "; try { var_dump(f54("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 56: "; try { var_dump(f54("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 57: "; try { var_dump(f54("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 58: "; try { var_dump(f54("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 59: "; try { var_dump(f54("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 60: "; try { var_dump(f54("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 61: "; try { var_dump(f54("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 62: "; try { var_dump(f54(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 63: "; try { var_dump(f54("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 64: "; try { var_dump(f54("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 65: "; try { var_dump(f54("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 66: "; try { var_dump(f54(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 67: "; try { var_dump(f54("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 68: "; try { var_dump(f54("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 69: "; try { var_dump(f54(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 70: "; try { var_dump(f54("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 71: "; try { var_dump(f54("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 72: "; try { var_dump(f54("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 73: "; try { var_dump(f54("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 74: "; try { var_dump(f54("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 75: "; try { var_dump(f54("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 76: "; try { var_dump(f54("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 77: "; try { var_dump(f54("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 78: "; try { var_dump(f54(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 79: "; try { var_dump(f54(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 80: "; try { var_dump(f54(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 81: "; try { var_dump(f54([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 82: "; try { var_dump(f54([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "54 83: "; try { var_dump(f54(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 0: "; try { var_dump(f55(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 1: "; try { var_dump(f55(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 2: "; try { var_dump(f55(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 3: "; try { var_dump(f55(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 4: "; try { var_dump(f55(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 5: "; try { var_dump(f55(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 6: "; try { var_dump(f55(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 7: "; try { var_dump(f55(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 8: "; try { var_dump(f55(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 9: "; try { var_dump(f55(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 10: "; try { var_dump(f55(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 11: "; try { var_dump(f55(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 12: "; try { var_dump(f55(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 13: "; try { var_dump(f55(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 14: "; try { var_dump(f55(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 15: "; try { var_dump(f55(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 16: "; try { var_dump(f55(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 17: "; try { var_dump(f55(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 18: "; try { var_dump(f55(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 19: "; try { var_dump(f55(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 20: "; try { var_dump(f55(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 21: "; try { var_dump(f55(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 22: "; try { var_dump(f55(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 23: "; try { var_dump(f55(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 24: "; try { var_dump(f55(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 25: "; try { var_dump(f55(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 26: "; try { var_dump(f55(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 27: "; try { var_dump(f55(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 28: "; try { var_dump(f55(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 29: "; try { var_dump(f55(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 30: "; try { var_dump(f55("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 31: "; try { var_dump(f55("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 32: "; try { var_dump(f55("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 33: "; try { var_dump(f55("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 34: "; try { var_dump(f55(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 35: "; try { var_dump(f55("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 36: "; try { var_dump(f55("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 37: "; try { var_dump(f55("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 38: "; try { var_dump(f55("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 39: "; try { var_dump(f55("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 40: "; try { var_dump(f55("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 41: "; try { var_dump(f55("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 42: "; try { var_dump(f55(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 43: "; try { var_dump(f55("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 44: "; try { var_dump(f55("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 45: "; try { var_dump(f55("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 46: "; try { var_dump(f55("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 47: "; try { var_dump(f55("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 48: "; try { var_dump(f55(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 49: "; try { var_dump(f55("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 50: "; try { var_dump(f55("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 51: "; try { var_dump(f55("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 52: "; try { var_dump(f55("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 53: "; try { var_dump(f55("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 54: "; try { var_dump(f55("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 55: "; try { var_dump(f55("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 56: "; try { var_dump(f55("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 57: "; try { var_dump(f55("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 58: "; try { var_dump(f55("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 59: "; try { var_dump(f55("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 60: "; try { var_dump(f55("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 61: "; try { var_dump(f55("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 62: "; try { var_dump(f55(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 63: "; try { var_dump(f55("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 64: "; try { var_dump(f55("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 65: "; try { var_dump(f55("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 66: "; try { var_dump(f55(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 67: "; try { var_dump(f55("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 68: "; try { var_dump(f55("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 69: "; try { var_dump(f55(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 70: "; try { var_dump(f55("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 71: "; try { var_dump(f55("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 72: "; try { var_dump(f55("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 73: "; try { var_dump(f55("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 74: "; try { var_dump(f55("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 75: "; try { var_dump(f55("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 76: "; try { var_dump(f55("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 77: "; try { var_dump(f55("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 78: "; try { var_dump(f55(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 79: "; try { var_dump(f55(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 80: "; try { var_dump(f55(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 81: "; try { var_dump(f55([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 82: "; try { var_dump(f55([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "55 83: "; try { var_dump(f55(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 0: "; try { var_dump(f56(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 1: "; try { var_dump(f56(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 2: "; try { var_dump(f56(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 3: "; try { var_dump(f56(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 4: "; try { var_dump(f56(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 5: "; try { var_dump(f56(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 6: "; try { var_dump(f56(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 7: "; try { var_dump(f56(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 8: "; try { var_dump(f56(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 9: "; try { var_dump(f56(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 10: "; try { var_dump(f56(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 11: "; try { var_dump(f56(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 12: "; try { var_dump(f56(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 13: "; try { var_dump(f56(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 14: "; try { var_dump(f56(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 15: "; try { var_dump(f56(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 16: "; try { var_dump(f56(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 17: "; try { var_dump(f56(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 18: "; try { var_dump(f56(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 19: "; try { var_dump(f56(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 20: "; try { var_dump(f56(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 21: "; try { var_dump(f56(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 22: "; try { var_dump(f56(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 23: "; try { var_dump(f56(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 24: "; try { var_dump(f56(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 25: "; try { var_dump(f56(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 26: "; try { var_dump(f56(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 27: "; try { var_dump(f56(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 28: "; try { var_dump(f56(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 29: "; try { var_dump(f56(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 30: "; try { var_dump(f56("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 31: "; try { var_dump(f56("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 32: "; try { var_dump(f56("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 33: "; try { var_dump(f56("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 34: "; try { var_dump(f56(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 35: "; try { var_dump(f56("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 36: "; try { var_dump(f56("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 37: "; try { var_dump(f56("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 38: "; try { var_dump(f56("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 39: "; try { var_dump(f56("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 40: "; try { var_dump(f56("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 41: "; try { var_dump(f56("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 42: "; try { var_dump(f56(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 43: "; try { var_dump(f56("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 44: "; try { var_dump(f56("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 45: "; try { var_dump(f56("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 46: "; try { var_dump(f56("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 47: "; try { var_dump(f56("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 48: "; try { var_dump(f56(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 49: "; try { var_dump(f56("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 50: "; try { var_dump(f56("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 51: "; try { var_dump(f56("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 52: "; try { var_dump(f56("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 53: "; try { var_dump(f56("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 54: "; try { var_dump(f56("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 55: "; try { var_dump(f56("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 56: "; try { var_dump(f56("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 57: "; try { var_dump(f56("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 58: "; try { var_dump(f56("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 59: "; try { var_dump(f56("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 60: "; try { var_dump(f56("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 61: "; try { var_dump(f56("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 62: "; try { var_dump(f56(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 63: "; try { var_dump(f56("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 64: "; try { var_dump(f56("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 65: "; try { var_dump(f56("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 66: "; try { var_dump(f56(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 67: "; try { var_dump(f56("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 68: "; try { var_dump(f56("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 69: "; try { var_dump(f56(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 70: "; try { var_dump(f56("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 71: "; try { var_dump(f56("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 72: "; try { var_dump(f56("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 73: "; try { var_dump(f56("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 74: "; try { var_dump(f56("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 75: "; try { var_dump(f56("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 76: "; try { var_dump(f56("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 77: "; try { var_dump(f56("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 78: "; try { var_dump(f56(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 79: "; try { var_dump(f56(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 80: "; try { var_dump(f56(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 81: "; try { var_dump(f56([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 82: "; try { var_dump(f56([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "56 83: "; try { var_dump(f56(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 0: "; try { var_dump(f57(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 1: "; try { var_dump(f57(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 2: "; try { var_dump(f57(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 3: "; try { var_dump(f57(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 4: "; try { var_dump(f57(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 5: "; try { var_dump(f57(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 6: "; try { var_dump(f57(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 7: "; try { var_dump(f57(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 8: "; try { var_dump(f57(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 9: "; try { var_dump(f57(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 10: "; try { var_dump(f57(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 11: "; try { var_dump(f57(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 12: "; try { var_dump(f57(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 13: "; try { var_dump(f57(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 14: "; try { var_dump(f57(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 15: "; try { var_dump(f57(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 16: "; try { var_dump(f57(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 17: "; try { var_dump(f57(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 18: "; try { var_dump(f57(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 19: "; try { var_dump(f57(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 20: "; try { var_dump(f57(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 21: "; try { var_dump(f57(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 22: "; try { var_dump(f57(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 23: "; try { var_dump(f57(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 24: "; try { var_dump(f57(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 25: "; try { var_dump(f57(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 26: "; try { var_dump(f57(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 27: "; try { var_dump(f57(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 28: "; try { var_dump(f57(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 29: "; try { var_dump(f57(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 30: "; try { var_dump(f57("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 31: "; try { var_dump(f57("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 32: "; try { var_dump(f57("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 33: "; try { var_dump(f57("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 34: "; try { var_dump(f57(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 35: "; try { var_dump(f57("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 36: "; try { var_dump(f57("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 37: "; try { var_dump(f57("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 38: "; try { var_dump(f57("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 39: "; try { var_dump(f57("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 40: "; try { var_dump(f57("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 41: "; try { var_dump(f57("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 42: "; try { var_dump(f57(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 43: "; try { var_dump(f57("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 44: "; try { var_dump(f57("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 45: "; try { var_dump(f57("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 46: "; try { var_dump(f57("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 47: "; try { var_dump(f57("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 48: "; try { var_dump(f57(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 49: "; try { var_dump(f57("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 50: "; try { var_dump(f57("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 51: "; try { var_dump(f57("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 52: "; try { var_dump(f57("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 53: "; try { var_dump(f57("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 54: "; try { var_dump(f57("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 55: "; try { var_dump(f57("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 56: "; try { var_dump(f57("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 57: "; try { var_dump(f57("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 58: "; try { var_dump(f57("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 59: "; try { var_dump(f57("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 60: "; try { var_dump(f57("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 61: "; try { var_dump(f57("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 62: "; try { var_dump(f57(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 63: "; try { var_dump(f57("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 64: "; try { var_dump(f57("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 65: "; try { var_dump(f57("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 66: "; try { var_dump(f57(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 67: "; try { var_dump(f57("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 68: "; try { var_dump(f57("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 69: "; try { var_dump(f57(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 70: "; try { var_dump(f57("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 71: "; try { var_dump(f57("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 72: "; try { var_dump(f57("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 73: "; try { var_dump(f57("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 74: "; try { var_dump(f57("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 75: "; try { var_dump(f57("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 76: "; try { var_dump(f57("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 77: "; try { var_dump(f57("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 78: "; try { var_dump(f57(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 79: "; try { var_dump(f57(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 80: "; try { var_dump(f57(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 81: "; try { var_dump(f57([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 82: "; try { var_dump(f57([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "57 83: "; try { var_dump(f57(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 0: "; try { var_dump(f58(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 1: "; try { var_dump(f58(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 2: "; try { var_dump(f58(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 3: "; try { var_dump(f58(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 4: "; try { var_dump(f58(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 5: "; try { var_dump(f58(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 6: "; try { var_dump(f58(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 7: "; try { var_dump(f58(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 8: "; try { var_dump(f58(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 9: "; try { var_dump(f58(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 10: "; try { var_dump(f58(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 11: "; try { var_dump(f58(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 12: "; try { var_dump(f58(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 13: "; try { var_dump(f58(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 14: "; try { var_dump(f58(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 15: "; try { var_dump(f58(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 16: "; try { var_dump(f58(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 17: "; try { var_dump(f58(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 18: "; try { var_dump(f58(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 19: "; try { var_dump(f58(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 20: "; try { var_dump(f58(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 21: "; try { var_dump(f58(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 22: "; try { var_dump(f58(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 23: "; try { var_dump(f58(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 24: "; try { var_dump(f58(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 25: "; try { var_dump(f58(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 26: "; try { var_dump(f58(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 27: "; try { var_dump(f58(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 28: "; try { var_dump(f58(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 29: "; try { var_dump(f58(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 30: "; try { var_dump(f58("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 31: "; try { var_dump(f58("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 32: "; try { var_dump(f58("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 33: "; try { var_dump(f58("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 34: "; try { var_dump(f58(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 35: "; try { var_dump(f58("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 36: "; try { var_dump(f58("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 37: "; try { var_dump(f58("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 38: "; try { var_dump(f58("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 39: "; try { var_dump(f58("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 40: "; try { var_dump(f58("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 41: "; try { var_dump(f58("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 42: "; try { var_dump(f58(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 43: "; try { var_dump(f58("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 44: "; try { var_dump(f58("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 45: "; try { var_dump(f58("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 46: "; try { var_dump(f58("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 47: "; try { var_dump(f58("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 48: "; try { var_dump(f58(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 49: "; try { var_dump(f58("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 50: "; try { var_dump(f58("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 51: "; try { var_dump(f58("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 52: "; try { var_dump(f58("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 53: "; try { var_dump(f58("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 54: "; try { var_dump(f58("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 55: "; try { var_dump(f58("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 56: "; try { var_dump(f58("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 57: "; try { var_dump(f58("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 58: "; try { var_dump(f58("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 59: "; try { var_dump(f58("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 60: "; try { var_dump(f58("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 61: "; try { var_dump(f58("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 62: "; try { var_dump(f58(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 63: "; try { var_dump(f58("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 64: "; try { var_dump(f58("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 65: "; try { var_dump(f58("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 66: "; try { var_dump(f58(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 67: "; try { var_dump(f58("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 68: "; try { var_dump(f58("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 69: "; try { var_dump(f58(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 70: "; try { var_dump(f58("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 71: "; try { var_dump(f58("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 72: "; try { var_dump(f58("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 73: "; try { var_dump(f58("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 74: "; try { var_dump(f58("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 75: "; try { var_dump(f58("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 76: "; try { var_dump(f58("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 77: "; try { var_dump(f58("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 78: "; try { var_dump(f58(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 79: "; try { var_dump(f58(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 80: "; try { var_dump(f58(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 81: "; try { var_dump(f58([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 82: "; try { var_dump(f58([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "58 83: "; try { var_dump(f58(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 0: "; try { var_dump(f59(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 1: "; try { var_dump(f59(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 2: "; try { var_dump(f59(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 3: "; try { var_dump(f59(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 4: "; try { var_dump(f59(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 5: "; try { var_dump(f59(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 6: "; try { var_dump(f59(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 7: "; try { var_dump(f59(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 8: "; try { var_dump(f59(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 9: "; try { var_dump(f59(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 10: "; try { var_dump(f59(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 11: "; try { var_dump(f59(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 12: "; try { var_dump(f59(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 13: "; try { var_dump(f59(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 14: "; try { var_dump(f59(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 15: "; try { var_dump(f59(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 16: "; try { var_dump(f59(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 17: "; try { var_dump(f59(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 18: "; try { var_dump(f59(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 19: "; try { var_dump(f59(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 20: "; try { var_dump(f59(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 21: "; try { var_dump(f59(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 22: "; try { var_dump(f59(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 23: "; try { var_dump(f59(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 24: "; try { var_dump(f59(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 25: "; try { var_dump(f59(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 26: "; try { var_dump(f59(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 27: "; try { var_dump(f59(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 28: "; try { var_dump(f59(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 29: "; try { var_dump(f59(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 30: "; try { var_dump(f59("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 31: "; try { var_dump(f59("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 32: "; try { var_dump(f59("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 33: "; try { var_dump(f59("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 34: "; try { var_dump(f59(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 35: "; try { var_dump(f59("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 36: "; try { var_dump(f59("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 37: "; try { var_dump(f59("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 38: "; try { var_dump(f59("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 39: "; try { var_dump(f59("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 40: "; try { var_dump(f59("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 41: "; try { var_dump(f59("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 42: "; try { var_dump(f59(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 43: "; try { var_dump(f59("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 44: "; try { var_dump(f59("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 45: "; try { var_dump(f59("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 46: "; try { var_dump(f59("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 47: "; try { var_dump(f59("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 48: "; try { var_dump(f59(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 49: "; try { var_dump(f59("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 50: "; try { var_dump(f59("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 51: "; try { var_dump(f59("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 52: "; try { var_dump(f59("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 53: "; try { var_dump(f59("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 54: "; try { var_dump(f59("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 55: "; try { var_dump(f59("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 56: "; try { var_dump(f59("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 57: "; try { var_dump(f59("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 58: "; try { var_dump(f59("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 59: "; try { var_dump(f59("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 60: "; try { var_dump(f59("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 61: "; try { var_dump(f59("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 62: "; try { var_dump(f59(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 63: "; try { var_dump(f59("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 64: "; try { var_dump(f59("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 65: "; try { var_dump(f59("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 66: "; try { var_dump(f59(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 67: "; try { var_dump(f59("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 68: "; try { var_dump(f59("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 69: "; try { var_dump(f59(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 70: "; try { var_dump(f59("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 71: "; try { var_dump(f59("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 72: "; try { var_dump(f59("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 73: "; try { var_dump(f59("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 74: "; try { var_dump(f59("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 75: "; try { var_dump(f59("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 76: "; try { var_dump(f59("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 77: "; try { var_dump(f59("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 78: "; try { var_dump(f59(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 79: "; try { var_dump(f59(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 80: "; try { var_dump(f59(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 81: "; try { var_dump(f59([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 82: "; try { var_dump(f59([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "59 83: "; try { var_dump(f59(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 0: "; try { var_dump(f60(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 1: "; try { var_dump(f60(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 2: "; try { var_dump(f60(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 3: "; try { var_dump(f60(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 4: "; try { var_dump(f60(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 5: "; try { var_dump(f60(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 6: "; try { var_dump(f60(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 7: "; try { var_dump(f60(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 8: "; try { var_dump(f60(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 9: "; try { var_dump(f60(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 10: "; try { var_dump(f60(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 11: "; try { var_dump(f60(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 12: "; try { var_dump(f60(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 13: "; try { var_dump(f60(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 14: "; try { var_dump(f60(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 15: "; try { var_dump(f60(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 16: "; try { var_dump(f60(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 17: "; try { var_dump(f60(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 18: "; try { var_dump(f60(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 19: "; try { var_dump(f60(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 20: "; try { var_dump(f60(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 21: "; try { var_dump(f60(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 22: "; try { var_dump(f60(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 23: "; try { var_dump(f60(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 24: "; try { var_dump(f60(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 25: "; try { var_dump(f60(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 26: "; try { var_dump(f60(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 27: "; try { var_dump(f60(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 28: "; try { var_dump(f60(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 29: "; try { var_dump(f60(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 30: "; try { var_dump(f60("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 31: "; try { var_dump(f60("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 32: "; try { var_dump(f60("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 33: "; try { var_dump(f60("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 34: "; try { var_dump(f60(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 35: "; try { var_dump(f60("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 36: "; try { var_dump(f60("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 37: "; try { var_dump(f60("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 38: "; try { var_dump(f60("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 39: "; try { var_dump(f60("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 40: "; try { var_dump(f60("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 41: "; try { var_dump(f60("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 42: "; try { var_dump(f60(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 43: "; try { var_dump(f60("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 44: "; try { var_dump(f60("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 45: "; try { var_dump(f60("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 46: "; try { var_dump(f60("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 47: "; try { var_dump(f60("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 48: "; try { var_dump(f60(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 49: "; try { var_dump(f60("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 50: "; try { var_dump(f60("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 51: "; try { var_dump(f60("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 52: "; try { var_dump(f60("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 53: "; try { var_dump(f60("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 54: "; try { var_dump(f60("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 55: "; try { var_dump(f60("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 56: "; try { var_dump(f60("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 57: "; try { var_dump(f60("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 58: "; try { var_dump(f60("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 59: "; try { var_dump(f60("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 60: "; try { var_dump(f60("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 61: "; try { var_dump(f60("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 62: "; try { var_dump(f60(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 63: "; try { var_dump(f60("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 64: "; try { var_dump(f60("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 65: "; try { var_dump(f60("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 66: "; try { var_dump(f60(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 67: "; try { var_dump(f60("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 68: "; try { var_dump(f60("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 69: "; try { var_dump(f60(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 70: "; try { var_dump(f60("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 71: "; try { var_dump(f60("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 72: "; try { var_dump(f60("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 73: "; try { var_dump(f60("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 74: "; try { var_dump(f60("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 75: "; try { var_dump(f60("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 76: "; try { var_dump(f60("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 77: "; try { var_dump(f60("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 78: "; try { var_dump(f60(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 79: "; try { var_dump(f60(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 80: "; try { var_dump(f60(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 81: "; try { var_dump(f60([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 82: "; try { var_dump(f60([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "60 83: "; try { var_dump(f60(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 0: "; try { var_dump(f61(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 1: "; try { var_dump(f61(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 2: "; try { var_dump(f61(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 3: "; try { var_dump(f61(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 4: "; try { var_dump(f61(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 5: "; try { var_dump(f61(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 6: "; try { var_dump(f61(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 7: "; try { var_dump(f61(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 8: "; try { var_dump(f61(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 9: "; try { var_dump(f61(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 10: "; try { var_dump(f61(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 11: "; try { var_dump(f61(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 12: "; try { var_dump(f61(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 13: "; try { var_dump(f61(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 14: "; try { var_dump(f61(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 15: "; try { var_dump(f61(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 16: "; try { var_dump(f61(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 17: "; try { var_dump(f61(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 18: "; try { var_dump(f61(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 19: "; try { var_dump(f61(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 20: "; try { var_dump(f61(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 21: "; try { var_dump(f61(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 22: "; try { var_dump(f61(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 23: "; try { var_dump(f61(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 24: "; try { var_dump(f61(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 25: "; try { var_dump(f61(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 26: "; try { var_dump(f61(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 27: "; try { var_dump(f61(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 28: "; try { var_dump(f61(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 29: "; try { var_dump(f61(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 30: "; try { var_dump(f61("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 31: "; try { var_dump(f61("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 32: "; try { var_dump(f61("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 33: "; try { var_dump(f61("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 34: "; try { var_dump(f61(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 35: "; try { var_dump(f61("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 36: "; try { var_dump(f61("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 37: "; try { var_dump(f61("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 38: "; try { var_dump(f61("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 39: "; try { var_dump(f61("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 40: "; try { var_dump(f61("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 41: "; try { var_dump(f61("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 42: "; try { var_dump(f61(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 43: "; try { var_dump(f61("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 44: "; try { var_dump(f61("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 45: "; try { var_dump(f61("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 46: "; try { var_dump(f61("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 47: "; try { var_dump(f61("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 48: "; try { var_dump(f61(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 49: "; try { var_dump(f61("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 50: "; try { var_dump(f61("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 51: "; try { var_dump(f61("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 52: "; try { var_dump(f61("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 53: "; try { var_dump(f61("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 54: "; try { var_dump(f61("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 55: "; try { var_dump(f61("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 56: "; try { var_dump(f61("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 57: "; try { var_dump(f61("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 58: "; try { var_dump(f61("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 59: "; try { var_dump(f61("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 60: "; try { var_dump(f61("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 61: "; try { var_dump(f61("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 62: "; try { var_dump(f61(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 63: "; try { var_dump(f61("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 64: "; try { var_dump(f61("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 65: "; try { var_dump(f61("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 66: "; try { var_dump(f61(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 67: "; try { var_dump(f61("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 68: "; try { var_dump(f61("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 69: "; try { var_dump(f61(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 70: "; try { var_dump(f61("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 71: "; try { var_dump(f61("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 72: "; try { var_dump(f61("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 73: "; try { var_dump(f61("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 74: "; try { var_dump(f61("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 75: "; try { var_dump(f61("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 76: "; try { var_dump(f61("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 77: "; try { var_dump(f61("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 78: "; try { var_dump(f61(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 79: "; try { var_dump(f61(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 80: "; try { var_dump(f61(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 81: "; try { var_dump(f61([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 82: "; try { var_dump(f61([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "61 83: "; try { var_dump(f61(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 0: "; try { var_dump(f62(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 1: "; try { var_dump(f62(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 2: "; try { var_dump(f62(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 3: "; try { var_dump(f62(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 4: "; try { var_dump(f62(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 5: "; try { var_dump(f62(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 6: "; try { var_dump(f62(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 7: "; try { var_dump(f62(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 8: "; try { var_dump(f62(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 9: "; try { var_dump(f62(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 10: "; try { var_dump(f62(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 11: "; try { var_dump(f62(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 12: "; try { var_dump(f62(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 13: "; try { var_dump(f62(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 14: "; try { var_dump(f62(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 15: "; try { var_dump(f62(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 16: "; try { var_dump(f62(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 17: "; try { var_dump(f62(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 18: "; try { var_dump(f62(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 19: "; try { var_dump(f62(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 20: "; try { var_dump(f62(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 21: "; try { var_dump(f62(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 22: "; try { var_dump(f62(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 23: "; try { var_dump(f62(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 24: "; try { var_dump(f62(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 25: "; try { var_dump(f62(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 26: "; try { var_dump(f62(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 27: "; try { var_dump(f62(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 28: "; try { var_dump(f62(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 29: "; try { var_dump(f62(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 30: "; try { var_dump(f62("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 31: "; try { var_dump(f62("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 32: "; try { var_dump(f62("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 33: "; try { var_dump(f62("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 34: "; try { var_dump(f62(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 35: "; try { var_dump(f62("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 36: "; try { var_dump(f62("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 37: "; try { var_dump(f62("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 38: "; try { var_dump(f62("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 39: "; try { var_dump(f62("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 40: "; try { var_dump(f62("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 41: "; try { var_dump(f62("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 42: "; try { var_dump(f62(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 43: "; try { var_dump(f62("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 44: "; try { var_dump(f62("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 45: "; try { var_dump(f62("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 46: "; try { var_dump(f62("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 47: "; try { var_dump(f62("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 48: "; try { var_dump(f62(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 49: "; try { var_dump(f62("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 50: "; try { var_dump(f62("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 51: "; try { var_dump(f62("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 52: "; try { var_dump(f62("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 53: "; try { var_dump(f62("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 54: "; try { var_dump(f62("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 55: "; try { var_dump(f62("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 56: "; try { var_dump(f62("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 57: "; try { var_dump(f62("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 58: "; try { var_dump(f62("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 59: "; try { var_dump(f62("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 60: "; try { var_dump(f62("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 61: "; try { var_dump(f62("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 62: "; try { var_dump(f62(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 63: "; try { var_dump(f62("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 64: "; try { var_dump(f62("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 65: "; try { var_dump(f62("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 66: "; try { var_dump(f62(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 67: "; try { var_dump(f62("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 68: "; try { var_dump(f62("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 69: "; try { var_dump(f62(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 70: "; try { var_dump(f62("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 71: "; try { var_dump(f62("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 72: "; try { var_dump(f62("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 73: "; try { var_dump(f62("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 74: "; try { var_dump(f62("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 75: "; try { var_dump(f62("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 76: "; try { var_dump(f62("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 77: "; try { var_dump(f62("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 78: "; try { var_dump(f62(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 79: "; try { var_dump(f62(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 80: "; try { var_dump(f62(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 81: "; try { var_dump(f62([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 82: "; try { var_dump(f62([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "62 83: "; try { var_dump(f62(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 0: "; try { var_dump(f63(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 1: "; try { var_dump(f63(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 2: "; try { var_dump(f63(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 3: "; try { var_dump(f63(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 4: "; try { var_dump(f63(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 5: "; try { var_dump(f63(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 6: "; try { var_dump(f63(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 7: "; try { var_dump(f63(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 8: "; try { var_dump(f63(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 9: "; try { var_dump(f63(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 10: "; try { var_dump(f63(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 11: "; try { var_dump(f63(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 12: "; try { var_dump(f63(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 13: "; try { var_dump(f63(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 14: "; try { var_dump(f63(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 15: "; try { var_dump(f63(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 16: "; try { var_dump(f63(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 17: "; try { var_dump(f63(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 18: "; try { var_dump(f63(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 19: "; try { var_dump(f63(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 20: "; try { var_dump(f63(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 21: "; try { var_dump(f63(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 22: "; try { var_dump(f63(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 23: "; try { var_dump(f63(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 24: "; try { var_dump(f63(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 25: "; try { var_dump(f63(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 26: "; try { var_dump(f63(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 27: "; try { var_dump(f63(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 28: "; try { var_dump(f63(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 29: "; try { var_dump(f63(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 30: "; try { var_dump(f63("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 31: "; try { var_dump(f63("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 32: "; try { var_dump(f63("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 33: "; try { var_dump(f63("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 34: "; try { var_dump(f63(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 35: "; try { var_dump(f63("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 36: "; try { var_dump(f63("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 37: "; try { var_dump(f63("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 38: "; try { var_dump(f63("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 39: "; try { var_dump(f63("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 40: "; try { var_dump(f63("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 41: "; try { var_dump(f63("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 42: "; try { var_dump(f63(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 43: "; try { var_dump(f63("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 44: "; try { var_dump(f63("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 45: "; try { var_dump(f63("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 46: "; try { var_dump(f63("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 47: "; try { var_dump(f63("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 48: "; try { var_dump(f63(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 49: "; try { var_dump(f63("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 50: "; try { var_dump(f63("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 51: "; try { var_dump(f63("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 52: "; try { var_dump(f63("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 53: "; try { var_dump(f63("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 54: "; try { var_dump(f63("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 55: "; try { var_dump(f63("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 56: "; try { var_dump(f63("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 57: "; try { var_dump(f63("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 58: "; try { var_dump(f63("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 59: "; try { var_dump(f63("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 60: "; try { var_dump(f63("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 61: "; try { var_dump(f63("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 62: "; try { var_dump(f63(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 63: "; try { var_dump(f63("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 64: "; try { var_dump(f63("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 65: "; try { var_dump(f63("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 66: "; try { var_dump(f63(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 67: "; try { var_dump(f63("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 68: "; try { var_dump(f63("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 69: "; try { var_dump(f63(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 70: "; try { var_dump(f63("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 71: "; try { var_dump(f63("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 72: "; try { var_dump(f63("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 73: "; try { var_dump(f63("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 74: "; try { var_dump(f63("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 75: "; try { var_dump(f63("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 76: "; try { var_dump(f63("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 77: "; try { var_dump(f63("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 78: "; try { var_dump(f63(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 79: "; try { var_dump(f63(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 80: "; try { var_dump(f63(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 81: "; try { var_dump(f63([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 82: "; try { var_dump(f63([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "63 83: "; try { var_dump(f63(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 0: "; try { var_dump(f64(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 1: "; try { var_dump(f64(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 2: "; try { var_dump(f64(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 3: "; try { var_dump(f64(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 4: "; try { var_dump(f64(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 5: "; try { var_dump(f64(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 6: "; try { var_dump(f64(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 7: "; try { var_dump(f64(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 8: "; try { var_dump(f64(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 9: "; try { var_dump(f64(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 10: "; try { var_dump(f64(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 11: "; try { var_dump(f64(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 12: "; try { var_dump(f64(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 13: "; try { var_dump(f64(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 14: "; try { var_dump(f64(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 15: "; try { var_dump(f64(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 16: "; try { var_dump(f64(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 17: "; try { var_dump(f64(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 18: "; try { var_dump(f64(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 19: "; try { var_dump(f64(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 20: "; try { var_dump(f64(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 21: "; try { var_dump(f64(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 22: "; try { var_dump(f64(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 23: "; try { var_dump(f64(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 24: "; try { var_dump(f64(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 25: "; try { var_dump(f64(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 26: "; try { var_dump(f64(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 27: "; try { var_dump(f64(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 28: "; try { var_dump(f64(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 29: "; try { var_dump(f64(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 30: "; try { var_dump(f64("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 31: "; try { var_dump(f64("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 32: "; try { var_dump(f64("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 33: "; try { var_dump(f64("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 34: "; try { var_dump(f64(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 35: "; try { var_dump(f64("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 36: "; try { var_dump(f64("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 37: "; try { var_dump(f64("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 38: "; try { var_dump(f64("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 39: "; try { var_dump(f64("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 40: "; try { var_dump(f64("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 41: "; try { var_dump(f64("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 42: "; try { var_dump(f64(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 43: "; try { var_dump(f64("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 44: "; try { var_dump(f64("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 45: "; try { var_dump(f64("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 46: "; try { var_dump(f64("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 47: "; try { var_dump(f64("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 48: "; try { var_dump(f64(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 49: "; try { var_dump(f64("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 50: "; try { var_dump(f64("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 51: "; try { var_dump(f64("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 52: "; try { var_dump(f64("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 53: "; try { var_dump(f64("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 54: "; try { var_dump(f64("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 55: "; try { var_dump(f64("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 56: "; try { var_dump(f64("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 57: "; try { var_dump(f64("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 58: "; try { var_dump(f64("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 59: "; try { var_dump(f64("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 60: "; try { var_dump(f64("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 61: "; try { var_dump(f64("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 62: "; try { var_dump(f64(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 63: "; try { var_dump(f64("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 64: "; try { var_dump(f64("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 65: "; try { var_dump(f64("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 66: "; try { var_dump(f64(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 67: "; try { var_dump(f64("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 68: "; try { var_dump(f64("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 69: "; try { var_dump(f64(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 70: "; try { var_dump(f64("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 71: "; try { var_dump(f64("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 72: "; try { var_dump(f64("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 73: "; try { var_dump(f64("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 74: "; try { var_dump(f64("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 75: "; try { var_dump(f64("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 76: "; try { var_dump(f64("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 77: "; try { var_dump(f64("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 78: "; try { var_dump(f64(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 79: "; try { var_dump(f64(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 80: "; try { var_dump(f64(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 81: "; try { var_dump(f64([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 82: "; try { var_dump(f64([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "64 83: "; try { var_dump(f64(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 0: "; try { var_dump(f65(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 1: "; try { var_dump(f65(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 2: "; try { var_dump(f65(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 3: "; try { var_dump(f65(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 4: "; try { var_dump(f65(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 5: "; try { var_dump(f65(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 6: "; try { var_dump(f65(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 7: "; try { var_dump(f65(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 8: "; try { var_dump(f65(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 9: "; try { var_dump(f65(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 10: "; try { var_dump(f65(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 11: "; try { var_dump(f65(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 12: "; try { var_dump(f65(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 13: "; try { var_dump(f65(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 14: "; try { var_dump(f65(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 15: "; try { var_dump(f65(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 16: "; try { var_dump(f65(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 17: "; try { var_dump(f65(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 18: "; try { var_dump(f65(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 19: "; try { var_dump(f65(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 20: "; try { var_dump(f65(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 21: "; try { var_dump(f65(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 22: "; try { var_dump(f65(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 23: "; try { var_dump(f65(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 24: "; try { var_dump(f65(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 25: "; try { var_dump(f65(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 26: "; try { var_dump(f65(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 27: "; try { var_dump(f65(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 28: "; try { var_dump(f65(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 29: "; try { var_dump(f65(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 30: "; try { var_dump(f65("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 31: "; try { var_dump(f65("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 32: "; try { var_dump(f65("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 33: "; try { var_dump(f65("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 34: "; try { var_dump(f65(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 35: "; try { var_dump(f65("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 36: "; try { var_dump(f65("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 37: "; try { var_dump(f65("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 38: "; try { var_dump(f65("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 39: "; try { var_dump(f65("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 40: "; try { var_dump(f65("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 41: "; try { var_dump(f65("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 42: "; try { var_dump(f65(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 43: "; try { var_dump(f65("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 44: "; try { var_dump(f65("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 45: "; try { var_dump(f65("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 46: "; try { var_dump(f65("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 47: "; try { var_dump(f65("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 48: "; try { var_dump(f65(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 49: "; try { var_dump(f65("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 50: "; try { var_dump(f65("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 51: "; try { var_dump(f65("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 52: "; try { var_dump(f65("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 53: "; try { var_dump(f65("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 54: "; try { var_dump(f65("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 55: "; try { var_dump(f65("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 56: "; try { var_dump(f65("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 57: "; try { var_dump(f65("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 58: "; try { var_dump(f65("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 59: "; try { var_dump(f65("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 60: "; try { var_dump(f65("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 61: "; try { var_dump(f65("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 62: "; try { var_dump(f65(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 63: "; try { var_dump(f65("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 64: "; try { var_dump(f65("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 65: "; try { var_dump(f65("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 66: "; try { var_dump(f65(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 67: "; try { var_dump(f65("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 68: "; try { var_dump(f65("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 69: "; try { var_dump(f65(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 70: "; try { var_dump(f65("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 71: "; try { var_dump(f65("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 72: "; try { var_dump(f65("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 73: "; try { var_dump(f65("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 74: "; try { var_dump(f65("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 75: "; try { var_dump(f65("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 76: "; try { var_dump(f65("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 77: "; try { var_dump(f65("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 78: "; try { var_dump(f65(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 79: "; try { var_dump(f65(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 80: "; try { var_dump(f65(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 81: "; try { var_dump(f65([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 82: "; try { var_dump(f65([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "65 83: "; try { var_dump(f65(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 0: "; try { var_dump(f66(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 1: "; try { var_dump(f66(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 2: "; try { var_dump(f66(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 3: "; try { var_dump(f66(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 4: "; try { var_dump(f66(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 5: "; try { var_dump(f66(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 6: "; try { var_dump(f66(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 7: "; try { var_dump(f66(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 8: "; try { var_dump(f66(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 9: "; try { var_dump(f66(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 10: "; try { var_dump(f66(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 11: "; try { var_dump(f66(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 12: "; try { var_dump(f66(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 13: "; try { var_dump(f66(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 14: "; try { var_dump(f66(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 15: "; try { var_dump(f66(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 16: "; try { var_dump(f66(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 17: "; try { var_dump(f66(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 18: "; try { var_dump(f66(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 19: "; try { var_dump(f66(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 20: "; try { var_dump(f66(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 21: "; try { var_dump(f66(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 22: "; try { var_dump(f66(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 23: "; try { var_dump(f66(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 24: "; try { var_dump(f66(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 25: "; try { var_dump(f66(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 26: "; try { var_dump(f66(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 27: "; try { var_dump(f66(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 28: "; try { var_dump(f66(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 29: "; try { var_dump(f66(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 30: "; try { var_dump(f66("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 31: "; try { var_dump(f66("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 32: "; try { var_dump(f66("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 33: "; try { var_dump(f66("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 34: "; try { var_dump(f66(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 35: "; try { var_dump(f66("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 36: "; try { var_dump(f66("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 37: "; try { var_dump(f66("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 38: "; try { var_dump(f66("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 39: "; try { var_dump(f66("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 40: "; try { var_dump(f66("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 41: "; try { var_dump(f66("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 42: "; try { var_dump(f66(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 43: "; try { var_dump(f66("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 44: "; try { var_dump(f66("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 45: "; try { var_dump(f66("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 46: "; try { var_dump(f66("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 47: "; try { var_dump(f66("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 48: "; try { var_dump(f66(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 49: "; try { var_dump(f66("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 50: "; try { var_dump(f66("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 51: "; try { var_dump(f66("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 52: "; try { var_dump(f66("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 53: "; try { var_dump(f66("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 54: "; try { var_dump(f66("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 55: "; try { var_dump(f66("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 56: "; try { var_dump(f66("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 57: "; try { var_dump(f66("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 58: "; try { var_dump(f66("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 59: "; try { var_dump(f66("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 60: "; try { var_dump(f66("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 61: "; try { var_dump(f66("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 62: "; try { var_dump(f66(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 63: "; try { var_dump(f66("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 64: "; try { var_dump(f66("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 65: "; try { var_dump(f66("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 66: "; try { var_dump(f66(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 67: "; try { var_dump(f66("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 68: "; try { var_dump(f66("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 69: "; try { var_dump(f66(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 70: "; try { var_dump(f66("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 71: "; try { var_dump(f66("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 72: "; try { var_dump(f66("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 73: "; try { var_dump(f66("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 74: "; try { var_dump(f66("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 75: "; try { var_dump(f66("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 76: "; try { var_dump(f66("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 77: "; try { var_dump(f66("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 78: "; try { var_dump(f66(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 79: "; try { var_dump(f66(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 80: "; try { var_dump(f66(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 81: "; try { var_dump(f66([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 82: "; try { var_dump(f66([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "66 83: "; try { var_dump(f66(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 0: "; try { var_dump(f67(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 1: "; try { var_dump(f67(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 2: "; try { var_dump(f67(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 3: "; try { var_dump(f67(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 4: "; try { var_dump(f67(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 5: "; try { var_dump(f67(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 6: "; try { var_dump(f67(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 7: "; try { var_dump(f67(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 8: "; try { var_dump(f67(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 9: "; try { var_dump(f67(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 10: "; try { var_dump(f67(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 11: "; try { var_dump(f67(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 12: "; try { var_dump(f67(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 13: "; try { var_dump(f67(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 14: "; try { var_dump(f67(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 15: "; try { var_dump(f67(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 16: "; try { var_dump(f67(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 17: "; try { var_dump(f67(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 18: "; try { var_dump(f67(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 19: "; try { var_dump(f67(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 20: "; try { var_dump(f67(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 21: "; try { var_dump(f67(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 22: "; try { var_dump(f67(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 23: "; try { var_dump(f67(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 24: "; try { var_dump(f67(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 25: "; try { var_dump(f67(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 26: "; try { var_dump(f67(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 27: "; try { var_dump(f67(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 28: "; try { var_dump(f67(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 29: "; try { var_dump(f67(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 30: "; try { var_dump(f67("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 31: "; try { var_dump(f67("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 32: "; try { var_dump(f67("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 33: "; try { var_dump(f67("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 34: "; try { var_dump(f67(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 35: "; try { var_dump(f67("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 36: "; try { var_dump(f67("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 37: "; try { var_dump(f67("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 38: "; try { var_dump(f67("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 39: "; try { var_dump(f67("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 40: "; try { var_dump(f67("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 41: "; try { var_dump(f67("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 42: "; try { var_dump(f67(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 43: "; try { var_dump(f67("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 44: "; try { var_dump(f67("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 45: "; try { var_dump(f67("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 46: "; try { var_dump(f67("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 47: "; try { var_dump(f67("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 48: "; try { var_dump(f67(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 49: "; try { var_dump(f67("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 50: "; try { var_dump(f67("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 51: "; try { var_dump(f67("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 52: "; try { var_dump(f67("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 53: "; try { var_dump(f67("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 54: "; try { var_dump(f67("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 55: "; try { var_dump(f67("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 56: "; try { var_dump(f67("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 57: "; try { var_dump(f67("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 58: "; try { var_dump(f67("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 59: "; try { var_dump(f67("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 60: "; try { var_dump(f67("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 61: "; try { var_dump(f67("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 62: "; try { var_dump(f67(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 63: "; try { var_dump(f67("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 64: "; try { var_dump(f67("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 65: "; try { var_dump(f67("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 66: "; try { var_dump(f67(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 67: "; try { var_dump(f67("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 68: "; try { var_dump(f67("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 69: "; try { var_dump(f67(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 70: "; try { var_dump(f67("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 71: "; try { var_dump(f67("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 72: "; try { var_dump(f67("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 73: "; try { var_dump(f67("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 74: "; try { var_dump(f67("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 75: "; try { var_dump(f67("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 76: "; try { var_dump(f67("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 77: "; try { var_dump(f67("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 78: "; try { var_dump(f67(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 79: "; try { var_dump(f67(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 80: "; try { var_dump(f67(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 81: "; try { var_dump(f67([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 82: "; try { var_dump(f67([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "67 83: "; try { var_dump(f67(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 0: "; try { var_dump(f68(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 1: "; try { var_dump(f68(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 2: "; try { var_dump(f68(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 3: "; try { var_dump(f68(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 4: "; try { var_dump(f68(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 5: "; try { var_dump(f68(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 6: "; try { var_dump(f68(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 7: "; try { var_dump(f68(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 8: "; try { var_dump(f68(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 9: "; try { var_dump(f68(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 10: "; try { var_dump(f68(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 11: "; try { var_dump(f68(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 12: "; try { var_dump(f68(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 13: "; try { var_dump(f68(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 14: "; try { var_dump(f68(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 15: "; try { var_dump(f68(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 16: "; try { var_dump(f68(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 17: "; try { var_dump(f68(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 18: "; try { var_dump(f68(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 19: "; try { var_dump(f68(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 20: "; try { var_dump(f68(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 21: "; try { var_dump(f68(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 22: "; try { var_dump(f68(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 23: "; try { var_dump(f68(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 24: "; try { var_dump(f68(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 25: "; try { var_dump(f68(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 26: "; try { var_dump(f68(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 27: "; try { var_dump(f68(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 28: "; try { var_dump(f68(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 29: "; try { var_dump(f68(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 30: "; try { var_dump(f68("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 31: "; try { var_dump(f68("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 32: "; try { var_dump(f68("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 33: "; try { var_dump(f68("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 34: "; try { var_dump(f68(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 35: "; try { var_dump(f68("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 36: "; try { var_dump(f68("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 37: "; try { var_dump(f68("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 38: "; try { var_dump(f68("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 39: "; try { var_dump(f68("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 40: "; try { var_dump(f68("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 41: "; try { var_dump(f68("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 42: "; try { var_dump(f68(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 43: "; try { var_dump(f68("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 44: "; try { var_dump(f68("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 45: "; try { var_dump(f68("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 46: "; try { var_dump(f68("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 47: "; try { var_dump(f68("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 48: "; try { var_dump(f68(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 49: "; try { var_dump(f68("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 50: "; try { var_dump(f68("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 51: "; try { var_dump(f68("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 52: "; try { var_dump(f68("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 53: "; try { var_dump(f68("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 54: "; try { var_dump(f68("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 55: "; try { var_dump(f68("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 56: "; try { var_dump(f68("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 57: "; try { var_dump(f68("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 58: "; try { var_dump(f68("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 59: "; try { var_dump(f68("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 60: "; try { var_dump(f68("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 61: "; try { var_dump(f68("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 62: "; try { var_dump(f68(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 63: "; try { var_dump(f68("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 64: "; try { var_dump(f68("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 65: "; try { var_dump(f68("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 66: "; try { var_dump(f68(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 67: "; try { var_dump(f68("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 68: "; try { var_dump(f68("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 69: "; try { var_dump(f68(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 70: "; try { var_dump(f68("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 71: "; try { var_dump(f68("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 72: "; try { var_dump(f68("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 73: "; try { var_dump(f68("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 74: "; try { var_dump(f68("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 75: "; try { var_dump(f68("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 76: "; try { var_dump(f68("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 77: "; try { var_dump(f68("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 78: "; try { var_dump(f68(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 79: "; try { var_dump(f68(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 80: "; try { var_dump(f68(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 81: "; try { var_dump(f68([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 82: "; try { var_dump(f68([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "68 83: "; try { var_dump(f68(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 0: "; try { var_dump(f69(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 1: "; try { var_dump(f69(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 2: "; try { var_dump(f69(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 3: "; try { var_dump(f69(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 4: "; try { var_dump(f69(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 5: "; try { var_dump(f69(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 6: "; try { var_dump(f69(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 7: "; try { var_dump(f69(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 8: "; try { var_dump(f69(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 9: "; try { var_dump(f69(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 10: "; try { var_dump(f69(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 11: "; try { var_dump(f69(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 12: "; try { var_dump(f69(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 13: "; try { var_dump(f69(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 14: "; try { var_dump(f69(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 15: "; try { var_dump(f69(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 16: "; try { var_dump(f69(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 17: "; try { var_dump(f69(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 18: "; try { var_dump(f69(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 19: "; try { var_dump(f69(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 20: "; try { var_dump(f69(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 21: "; try { var_dump(f69(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 22: "; try { var_dump(f69(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 23: "; try { var_dump(f69(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 24: "; try { var_dump(f69(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 25: "; try { var_dump(f69(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 26: "; try { var_dump(f69(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 27: "; try { var_dump(f69(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 28: "; try { var_dump(f69(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 29: "; try { var_dump(f69(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 30: "; try { var_dump(f69("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 31: "; try { var_dump(f69("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 32: "; try { var_dump(f69("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 33: "; try { var_dump(f69("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 34: "; try { var_dump(f69(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 35: "; try { var_dump(f69("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 36: "; try { var_dump(f69("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 37: "; try { var_dump(f69("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 38: "; try { var_dump(f69("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 39: "; try { var_dump(f69("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 40: "; try { var_dump(f69("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 41: "; try { var_dump(f69("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 42: "; try { var_dump(f69(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 43: "; try { var_dump(f69("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 44: "; try { var_dump(f69("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 45: "; try { var_dump(f69("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 46: "; try { var_dump(f69("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 47: "; try { var_dump(f69("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 48: "; try { var_dump(f69(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 49: "; try { var_dump(f69("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 50: "; try { var_dump(f69("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 51: "; try { var_dump(f69("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 52: "; try { var_dump(f69("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 53: "; try { var_dump(f69("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 54: "; try { var_dump(f69("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 55: "; try { var_dump(f69("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 56: "; try { var_dump(f69("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 57: "; try { var_dump(f69("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 58: "; try { var_dump(f69("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 59: "; try { var_dump(f69("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 60: "; try { var_dump(f69("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 61: "; try { var_dump(f69("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 62: "; try { var_dump(f69(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 63: "; try { var_dump(f69("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 64: "; try { var_dump(f69("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 65: "; try { var_dump(f69("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 66: "; try { var_dump(f69(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 67: "; try { var_dump(f69("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 68: "; try { var_dump(f69("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 69: "; try { var_dump(f69(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 70: "; try { var_dump(f69("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 71: "; try { var_dump(f69("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 72: "; try { var_dump(f69("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 73: "; try { var_dump(f69("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 74: "; try { var_dump(f69("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 75: "; try { var_dump(f69("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 76: "; try { var_dump(f69("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 77: "; try { var_dump(f69("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 78: "; try { var_dump(f69(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 79: "; try { var_dump(f69(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 80: "; try { var_dump(f69(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 81: "; try { var_dump(f69([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 82: "; try { var_dump(f69([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "69 83: "; try { var_dump(f69(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 0: "; try { var_dump(f70(0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 1: "; try { var_dump(f70(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 2: "; try { var_dump(f70(-1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 3: "; try { var_dump(f70(9007199254740992)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 4: "; try { var_dump(f70(9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 5: "; try { var_dump(f70(-9007199254740993)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 6: "; try { var_dump(f70(PHP_INT_MAX)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 7: "; try { var_dump(f70(PHP_INT_MIN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 8: "; try { var_dump(f70(0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 9: "; try { var_dump(f70(-0.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 10: "; try { var_dump(f70(1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 11: "; try { var_dump(f70(-1.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 12: "; try { var_dump(f70(1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 13: "; try { var_dump(f70(-1.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 14: "; try { var_dump(f70(0.5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 15: "; try { var_dump(f70(9007199254740993.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 16: "; try { var_dump(f70(9.2233720368547748E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 17: "; try { var_dump(f70(9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 18: "; try { var_dump(f70(-9.2233720368547758E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 19: "; try { var_dump(f70(-9.2233720368547778E+18)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 20: "; try { var_dump(f70(1e20)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 21: "; try { var_dump(f70(NAN)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 22: "; try { var_dump(f70(INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 23: "; try { var_dump(f70(-INF)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 24: "; try { var_dump(f70(0.1+0.2)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 25: "; try { var_dump(f70(1e14)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 26: "; try { var_dump(f70(1e15)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 27: "; try { var_dump(f70(1e-5)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 28: "; try { var_dump(f70(123456789012345.0)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 29: "; try { var_dump(f70(-1e-10)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 30: "; try { var_dump(f70("0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 31: "; try { var_dump(f70("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 32: "; try { var_dump(f70("-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 33: "; try { var_dump(f70("5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 34: "; try { var_dump(f70(" 5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 35: "; try { var_dump(f70("5 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 36: "; try { var_dump(f70("\n\t\v\f\r 5 \r\n")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 37: "; try { var_dump(f70("+5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 38: "; try { var_dump(f70("-0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 39: "; try { var_dump(f70("-0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 40: "; try { var_dump(f70("010")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 41: "; try { var_dump(f70("5.")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 42: "; try { var_dump(f70(".5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 43: "; try { var_dump(f70("5.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 44: "; try { var_dump(f70("5.5")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 45: "; try { var_dump(f70("1e2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 46: "; try { var_dump(f70("1E-2")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 47: "; try { var_dump(f70("1e-1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 48: "; try { var_dump(f70(" 1.0e3 ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 49: "; try { var_dump(f70("0.9999999999999999999")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 50: "; try { var_dump(f70("9223372036854775807")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 51: "; try { var_dump(f70("9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 52: "; try { var_dump(f70("-9223372036854775808")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 53: "; try { var_dump(f70("-9223372036854775809")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 54: "; try { var_dump(f70("1e100")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 55: "; try { var_dump(f70("1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 56: "; try { var_dump(f70("-1e1000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 57: "; try { var_dump(f70("0x10")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 58: "; try { var_dump(f70("0b1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 59: "; try { var_dump(f70("0o7")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 60: "; try { var_dump(f70("1_000")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 61: "; try { var_dump(f70("")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 62: "; try { var_dump(f70(" ")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 63: "; try { var_dump(f70("\x005")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 64: "; try { var_dump(f70("5\x00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 65: "; try { var_dump(f70("5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 66: "; try { var_dump(f70(" 5abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 67: "; try { var_dump(f70("5 abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 68: "; try { var_dump(f70("1e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 69: "; try { var_dump(f70(".")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 70: "; try { var_dump(f70("abc")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 71: "; try { var_dump(f70("INF")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 72: "; try { var_dump(f70("NAN")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 73: "; try { var_dump(f70("1.5e")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 74: "; try { var_dump(f70("true")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 75: "; try { var_dump(f70("0.0")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 76: "; try { var_dump(f70("00")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 77: "; try { var_dump(f70("false")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 78: "; try { var_dump(f70(true)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 79: "; try { var_dump(f70(false)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 80: "; try { var_dump(f70(null)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 81: "; try { var_dump(f70([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 82: "; try { var_dump(f70([0])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "70 83: "; try { var_dump(f70(new stdClass)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
