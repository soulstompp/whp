<?php
echo "before\n";
function f($x) {
    return match ($x) {
        1 => 'one',
        default => match ($x) { 2 => 'two', default => 'many' },
        3 => 'three',
        default => 'none',
    };
}
