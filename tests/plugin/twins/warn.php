<?php require __DIR__ . '/plugin.php';
// A plugin's call PHP would warn in: refused by name until whp prints warnings.
echo "before\n";
var_dump(WhpTest\warn('careful'));
echo "after\n";
