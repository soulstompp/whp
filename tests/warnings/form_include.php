<?php
echo "main\n";
include 'inc/w_inc.php';
include './inc/w_inc.php';
include __DIR__ . '/inc/w_inc.php';
include 'sub/../inc/w_inc.php';
inc_fn();
$f = 'inc/w_inc.php';
include $f;
echo "end\n";
