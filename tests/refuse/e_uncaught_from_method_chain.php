<?php
class A { function one() { return $this->two(); } function two() { return static::three(); } static function three() { throw new LogicException("three"); } }
(new A)->one();
