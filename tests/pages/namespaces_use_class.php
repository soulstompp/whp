<?php namespace A { class C { function n() { return __CLASS__; } } } namespace B { use A\C as D; echo (new D)->n(), "\n"; }
