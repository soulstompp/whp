<?php namespace A; class C { function m($a) { throw new \RuntimeException("r"); } static function s() { (new self)->m([1]); } } C::s();
