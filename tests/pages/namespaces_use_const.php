<?php namespace A { const K = 4; } namespace B { use const A\K; echo K, "\n"; }
