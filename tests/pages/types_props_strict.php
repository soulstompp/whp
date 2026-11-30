<?php declare(strict_types=1);
// t() unwrapped: each case catches its own throw
class T { public int $n = 0; public float $f = 0.0; }
echo "1: "; try { $t = new T; $t->n = "7"; var_dump($t->n); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { $t = new T; $t->f = 7; var_dump($t->f); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
