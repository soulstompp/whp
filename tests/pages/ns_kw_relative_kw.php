<?php namespace A\echo { function f() { return __FUNCTION__; } } namespace A { echo namespace\echo\f(), "\n"; }
