<?php
#[AllowDynamicProperties] class N { function __destruct() { $GLOBALS['dead']++; } }
$dead = 0;
function tree() { $p = new N; $p->kids = []; for ($k = 0; $k < 3; $k++) { $c = new N; $c->parent = $p; $p->kids[] = $c; } }
$seen = 0;
for ($i = 0; $i < 5000; $i++) { tree(); if ($dead !== $seen) { echo "call ", $i, " dead ", $dead, "\n"; $seen = $dead; } }
echo "end dead ", $dead, "\n";
