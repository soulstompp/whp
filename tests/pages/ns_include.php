<?php
namespace A;
use B\BC as Z;
function f() { return 'A\f'; }
echo "1: main [", __NAMESPACE__, "]\n";
include __DIR__ . '/inc/ns_b.php';
echo "2: ", Z::class, " ", \B\bf(), " ", \B\BK, "\n";
include __DIR__ . '/inc/ns_plain.php';
echo "3: ", \plain_fn(), " ", plain_fn(), " ", \PLAIN_K, " ", PLAIN_K, " (a plain included file declares global names; fallback finds them)\n";
include __DIR__ . '/inc/ns_a.php';
echo "4: ", af(), "\n";
echo "5: ", include __DIR__ . '/inc/returns.php', "\n";
include __DIR__ . '/inc/braced.php';
echo "6: ", \P\pf(), " ", braced_global(), "\n";
function inner() { $local = 1; include __DIR__ . '/inc/in_fn.php'; }
inner();
echo "7: ", \from_inside(), " (included inside a namespaced function: still global)\n";
echo "8: [", __NAMESPACE__, "] (after the includes, main's namespace)\n";
include __DIR__ . '/inc/uses_alias.php';
echo "9: ", Z::class, " (each file has its own use; same alias in both)\n";
