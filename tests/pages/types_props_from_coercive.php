<?php
require __DIR__ . '/inc/types_strict_props_inc.php';
require __DIR__ . '/inc/types_coercive_props_inc.php';
echo "1: "; try { $o = new SC; $o->n = "5"; var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2: "; try { $o = new SC; $o->set("5"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3: "; try { $o = new SC; s_prop($o, "5"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4: "; try { $o = new SC; s_write($o->n, "5"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5: "; try { $o = new CC; s_write($o->n, "5"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6: "; try { $o = new SC; $r = &$o->n; s_write($r, "6"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7: "; try { $o = new SC; $r = &$o->n; $r = "7"; var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9: "; try { $o = new SC; $o->setr($o->n, "9"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "10: "; try { $o = new CC; s_inc($o->n); var_dump($o->n); $o->n = PHP_INT_MAX; s_inc($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "11: "; try { $o = new CC; s_concat($o->n); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "12: "; try { $o = new CC; $o->f = 5; s_write($o->f, 7); var_dump($o->f); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "14: "; try { $o = new SC; $a = s_mk($o); $a[0] = "15"; var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
