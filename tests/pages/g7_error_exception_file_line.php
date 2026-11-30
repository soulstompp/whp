<?php
// ErrorException: a file given makes the line 0, unless a line is given too.
$e = new ErrorException("a", 0, E_ERROR, null);
var_dump($e->getLine());
$e = new ErrorException("b", 0, E_ERROR, null, 123);
var_dump($e->getLine());
$e = new ErrorException("c", 0, E_ERROR, "abc.php");
var_dump($e->getFile(), $e->getLine());
$e = new ErrorException("d", 0, E_ERROR, "abc.php", null);
var_dump($e->getFile(), $e->getLine());
$e = new ErrorException("e", 0, E_ERROR, "abc.php", 7);
var_dump($e->getFile(), $e->getLine());
