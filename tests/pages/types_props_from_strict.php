<?php declare(strict_types=1);
require __DIR__ . '/inc/types_strict_props_inc.php';
require __DIR__ . '/inc/types_coercive_props_inc.php';
echo "1: "; try { $o = new CC; $o->n = "5"; var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2: "; try { $o = new CC; $o->set("5"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "3: "; try { $o = new CC; c_prop($o, "5"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4: "; try { $o = new CC; c_write($o->n, "5"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "5: "; try { $o = new SC; c_write($o->n, "5"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "6: "; try { $o = new CC; $r = &$o->n; c_write($r, "6"); var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "7: "; try { $o = new CC; $r = &$o->n; $r = "7"; var_dump($o->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
