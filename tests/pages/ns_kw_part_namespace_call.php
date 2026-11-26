<?php namespace A\namespace { function f() { return __FUNCTION__; } } namespace { echo A\namespace\f(), "\n"; }
