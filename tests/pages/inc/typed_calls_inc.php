<?php
declare(strict_types=1);
// typed_calls' strict half: its calls take an int into float, its returns an int into float.
function sw(float $x): float { return $x + 0.5; }
function sr(int $x): float { return $x; }
function strict_round(int $i): int { return (int) (sw($i) + sr($i)); }
