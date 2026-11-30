<?php
// A null a built-in is passed inside a generator: the handler is called before the built-in
// runs, and a throw from it lands in the generator.
function h($n, $s, $f, $l) { echo "h $s $l\n"; return true; }
set_error_handler('h');
function gen() { echo "g1\n"; yield strlen(null); echo "g2\n"; yield strtoupper(null); }
foreach (gen() as $v) var_dump($v);
function ht($n, $s, $f, $l) { throw new Exception("t: $s"); }
set_error_handler('ht');
function gen2() { try { yield strlen(null); } catch (Exception $e) { echo "in gen ", $e->getMessage(), "\n"; yield 7; } }
foreach (gen2() as $v) var_dump($v);
function gen3() { yield str_contains(null, "a"); }
try { foreach (gen3() as $v) var_dump($v); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
echo "end\n";
