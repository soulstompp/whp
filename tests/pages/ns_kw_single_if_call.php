<?php namespace if { function f() { return __FUNCTION__; } } namespace { echo \if\f(), " ", if\f(), "\n"; }
