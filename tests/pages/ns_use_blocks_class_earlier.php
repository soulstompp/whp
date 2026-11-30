<?php
namespace X { class C {} }
namespace X { use A\C; echo C::class, "\n"; }
