<?php
$a = ['x' => 1];
register_shutdown_function(function () { global $a, $o; var_dump($a); $a['x'] = 2; var_dump($o); echo spl_object_id(new stdClass), "\n"; });
$o = new stdClass;
function f(&$r, $o) { $r['y'] = 3; $q = $o; $z = new stdClass; trigger_error('custom', E_USER_ERROR); }
f($a, $o);
