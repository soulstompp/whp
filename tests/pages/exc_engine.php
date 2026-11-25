<?php
// (a declaration only exc_engine_later.php needs)
// 1: at 5b2
// 2: at 5b2
// 3: at 5b2
// 4: at 5b2
echo "5: "; try { $r = fmod(1, 0); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 6: at 5b2
echo "7: "; try { $r = PHP_INT_MIN % -1; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 8: at 5b2
// 9: at 5b2
// 10: at 5b2
// 11: at 5b2
// 12: at 5b2
// 13: in exc_engine_later.php
// 14: at 5b2
// 15: at 5b2
// 16: at 5b2
// 17: at 5b2
// 18: at 5b2
// 19: at 5b2
// 20: at 5b2
// 21: at 5b2
// 22: at 5b2
// 23: at 5b2
// 24: at 5b2
// 25: in exc_engine_later.php
// 26: at 5b2
// 27: at 5b2
// 28: at 5b2
// 29: in exc_engine_later.php
// 30: at 5b2
// 31: at 5b2
// 32: in exc_engine_later.php
// 33: in exc_engine_later.php
// 34: at 5b2
// 35: at 5b2
// 36: at 5b2
// 37: in exc_engine_later.php
echo "38: "; try { $r = PHP_INT_MAX + 1; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "39: "; try { $r = 2 ** -1; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 40: in exc_engine_later.php
// 41: in exc_engine_later.php
// 42: in exc_engine_later.php
// 43: at 5b2
// 44: at 5b2
// 45: at 5b2
// 46: in exc_engine_later.php
// 47: at 5b2
// 48: at 5b2
// 49: at 5b2
// 50: at 5b2
// 51: at 5b2
// 52: at 5b2
echo "53: "; try { $r = -1 << 64; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
echo "54: "; try { $r = 1 << 64; echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
// 55: in exc_engine_later.php
// 56: in exc_engine_later.php
// 57: at 5b2
// 58: at 5b2
// 59: at 5b2
// 60: in exc_engine_later.php
// 61: in exc_engine_later.php
// 62: at 5b2
// 63: at 5b2
// 64: at 5b2
// 65: at 5b2
// 66: at 5b2
// 67: at 5b2
// 68: in exc_engine_later.php
// 69: in exc_engine_later.php
echo "70: "; try { $r = [1, 2][5] ?? throw new OutOfRangeException("idx"); echo "no error: "; var_dump($r); } catch (Throwable $t) { echo get_class($t), ": ", $t->getMessage(), "\n"; }
