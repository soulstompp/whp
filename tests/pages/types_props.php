<?php
// t() unwrapped: each case catches its own throw
class T { public int $n = 0; public ?string $s = null; public int $u; public float $f = 1; public int|string $us = 0; }
echo "1: "; try { $t = new T; $t->n = "7"; var_dump($t->n); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { $t = new T; $t->n = "x"; var_dump($t->n); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { $t = new T; $t->n = null; var_dump($t->n); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { $t = new T; var_dump($t->u); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { $t = new T; var_dump($t->f); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { $t = new T; $t->s = 5; var_dump($t->s); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { $t = new T; $r = &$t->n; $r = "9"; var_dump($t->n); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { $t = new T; $r = &$t->n; $r = "x"; var_dump($t->n); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "9: "; try { $t = new T; $t->n = PHP_INT_MAX; $t->n++; var_dump($t->n); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { $t = new T; $t->us = 1.0; var_dump($t->us); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
