<?php
class T { public int $n = 0; public int $u; public ?int $nu = null; public float $f = 0.0; public string $s = ""; public bool $b = false;
  public int|string $is = 0; public ?T $t = null; public array $a = []; public array $ua; public int|float $if = 0; public iterable $it = [];
  public static int $sn = 0; public static ?string $ss = null; public static int $su; public mixed $m; public object $o; public self $me; public false|int $fi = 0; }
echo "1: "; try { $t = new T; var_dump(isset($t->u)); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { $t = new T; var_dump($t); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { $t = new T; print_r($t); echo "\n"; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { $t = new T; unset($t->n); var_dump($t->n); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { $t = new T; $t->u++; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { $t = new T; $t->u .= "x"; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { $t = new T; $t->ua[] = 1; var_dump($t->ua); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { $t = new T; $t->u[] = 1; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "9: "; try { $t = new T; $t->n = PHP_INT_MIN; $t->n--; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { $t = new T; $t->if = PHP_INT_MAX; $t->if++; var_dump($t->if); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "11: "; try { $t = new T; $t->nu++; var_dump($t->nu); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "13: "; try { $t = new T; $t->s = "9"; $t->s++; var_dump($t->s); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "14: "; try { $t = new T; $t->n = PHP_INT_MAX; ++$t->n; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { $t = new T; $t->n = PHP_INT_MAX; $t->n += 1; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "17: "; try { $t = new T; $t->is = true; var_dump($t->is); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "18: "; try { $t = new T; $t->t = new stdClass; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "19: "; try { $t = new T; $t->me = $t; var_dump($t->me === $t); $t->me = new stdClass; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "20: "; try { var_dump(T::$su); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "21: "; try { T::$sn = "5"; var_dump(T::$sn); T::$sn = "x"; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "22: "; try { T::$ss = 5; var_dump(T::$ss); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "23: "; try { T::$sn = PHP_INT_MAX; T::$sn++; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "25: "; try { $t = new T; $r = &$t->n; unset($r); $r = "x"; var_dump($t->n); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "26: "; try { $t = new T; $r = &$t->n; $r2 = &$t->f; $r = &$r2; $r = "x"; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "30: "; try { $t = new T; $u = new T; $r = &$t->n; $u->if = &$r; $r = "7"; var_dump($t->n, $u->if); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "32: "; try { $t = new T; $r = &$t->n; $r++; var_dump($t->n); $t->n = PHP_INT_MAX; $r++; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "33: "; try { $t = new T; $r = &$t->n; $r .= "1"; var_dump($t->n); $r .= "x"; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "34: "; try { $t = new T; foreach ([1, "2", "x"] as $t->n) { var_dump($t->n); } } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "35: "; try { $t = new T; [$t->n, $t->f] = ["3", 4]; var_dump($t->n, $t->f); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "36: "; try { $t = new T; $t->a = [3, 1, 2]; sort($t->a); var_dump($t->a); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "37: "; try { $t = new T; $t->fi = false; var_dump($t->fi); $t->fi = true; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "38: "; try { $t = new T; $t->n = 5; $x = $t->n; $x = "y"; var_dump($t->n); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "39: "; try { $t = new T; $t->u = 5; unset($t->u); var_dump(isset($t->u)); var_dump($t->u); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "40: "; try { $t = new T; $t->o = "x"; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "41: "; try { $t = new T; var_dump($t->m ?? "dflt"); var_dump($t->m); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "42: "; try { $t = new T; $t->n = null; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "43: "; try { $t = new T; $t->n = 2; $t->n **= 70; } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "45: "; try { $t = new T; $t->n = 8; $t->n /= 2; var_dump($t->n); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "46: "; try { $t = new T; $t->f = 1; $t->f++; var_dump($t->f); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
