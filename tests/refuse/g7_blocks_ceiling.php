<?php
// A request whose blocks keep what PHP lets go of: each string made here PHP frees as the next
// takes its place. With the process's address space unlimited, as here, whp holds them all and
// gives PHP's bytes; under a limit it refuses past a third of it.
$s = str_repeat("x", 1 << 20);
for ($i = 0; $i < 200; $i++) {
    $t = $s . $i;
}
echo strlen($t), "\n";
