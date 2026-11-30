<?php
echo "x";
$e = new Exception(code: 3, message: "m");
var_dump($e->getMessage(), $e->getCode());
$f = new RuntimeException(previous: $e);
var_dump($f->getPrevious() === $e);
throw new LogicException(...["message" => "z"]);
