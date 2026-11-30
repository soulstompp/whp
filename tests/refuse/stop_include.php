<?php
function g() {
    echo "before\n";
    include __DIR__ . '/stop_include_target.inc';
    echo "after\n";
}
g();
