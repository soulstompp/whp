<?php
function spin($x) {
    yield $x;
    for ($i = 0; ; $i++) {
    }
}
function drive($g) {
    $g->current();
    $g->next();
}
echo "limit ", ini_get('max_execution_time'), "\n";
drive(spin('a'));
