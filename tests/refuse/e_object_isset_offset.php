<?php
$o = new stdClass;
var_dump(isset($o[0]));
var_dump(isset($o->a['k']));
echo "after\n";
