<?php namespace X; function f() { return __FUNCTION__; } use function X\f; echo f(), "\n";
