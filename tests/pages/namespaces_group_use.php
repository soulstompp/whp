<?php namespace A { function f() { return "f"; } function g() { return "g"; } } namespace B { use function A\{f, g}; echo f(), g(), "\n"; }
