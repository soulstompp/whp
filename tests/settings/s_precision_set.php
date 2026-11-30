<?php
// The page's own precision may be set to what it was started with, and its serialize_precision
// to any value.
echo 1/3, " ", ini_get('precision'), "\n";
var_dump(ini_set('precision', '4'), ini_set('precision', '-2'), ini_get('precision'));
echo 1/3, " ", 0.1 + 0.2, "\n";
var_dump(ini_set('serialize_precision', '5'));
var_dump(1/3);
echo json_encode([1/3]), " ", var_export(1/3, true), "\n";
ini_restore('serialize_precision');
var_dump(1/3);
var_dump(ini_set('serialize_precision', '-1'), ini_set('serialize_precision', '-3'));
echo json_encode(0.1 + 0.2), "\n";
