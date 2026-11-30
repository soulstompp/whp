<?php
function show($e) {
    foreach ($e->getTrace() as $i => $t) {
        echo "#$i ", $t['file'], ":", $t['line'], " ", $t['function'], "(";
        foreach ($t['args'] ?? [] as $a) { echo is_array($a) ? 'Array' : $a, " "; }
        echo ")\n";
    }
    echo $e->getMessage(), " at ", $e->getFile(), ":", $e->getLine(), "\n";
}
function f($n) { return include 'inc/exc_inc_one.php'; }
try { f(1); } catch (Exception $e) { show($e); }
try { include 'inc/exc_inc_top.php'; } catch (Exception $e) { show($e); }
try { require_once __DIR__ . '/inc/exc_inc_top.php'; } catch (Exception $e) { show($e); }
echo "end\n";
