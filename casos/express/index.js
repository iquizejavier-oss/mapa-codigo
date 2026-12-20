const express = require('express');
const clientes = require('./rutas/clientes');
const app = express();
app.use(express.json());
app.use('/api/clientes', clientes);
app.listen(3000);
