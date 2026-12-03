// A mesma tela "pesada" para as duas bibliotecas: muda só o prefixo das tags (uui- ou d-).
//   buildScreen(prefixo, k)  devolve o HTML: cabeçalho e k blocos, cada um com formulário, tabela, grade de cartões
//                            e duas listas virtuais de 10.000 registros. k = 0 é só o cabeçalho (custo fixo).
//   wireLists(prefixo)       renderiza as linhas das listas virtuais conforme o evento uui-range.
(function () {
  var CITIES = ['São Paulo', 'Recife', 'Curitiba', 'Belém', 'Porto Alegre', 'Manaus', 'Salvador', 'Goiânia'];
  var STATUS = ['Ativo', 'Pendente', 'Bloqueado', 'Em análise'];

  window.buildScreen = function (p, k) {
    var t = function (tag, attrs, inner) {
      return '<' + p + tag + (attrs ? ' ' + attrs : '') + '>' + (inner || '') + '</' + p + tag + '>';
    };
    var r, c, i;
    var html = t('row', 'justify="between"',
      t('text', 'size="title"', 'Painel de operações') +
      t('row', '', t('button', 'variant="text"', 'Exportar') + t('button', 'variant="outlined"', 'Filtrar') +
        t('button', 'variant="outlined"', 'Atualizar') + t('button', '', 'Novo registro')));
    for (var b = 0; b < k; b++) {
      // Formulário: 16 campos, 8 opções, 3 ações.
      var form = t('text', 'slot="title" size="title"', 'Cadastro ' + (b + 1));
      for (r = 0; r < 4; r++) {
        var fields = '';
        for (c = 0; c < 4; c++) {
          i = r * 4 + c + 1;
          fields += t('text-field', 'grow label="Campo ' + i + '"',
            '<input aria-label="Campo ' + i + '"' + ((r + c) % 3 ? '' : ' value="Valor ' + i + '"') + ' />');
        }
        form += t('row', '', fields);
      }
      for (r = 0; r < 2; r++) {
        var opts = '';
        for (c = 0; c < 4; c++) opts += t('checkbox', 'grow' + ((r + c) % 2 ? ' checked' : ''), 'Opção ' + (r * 4 + c + 1));
        form += t('row', '', opts);
      }
      form += t('button', 'slot="actions" variant="text"', 'Cancelar') +
        t('button', 'slot="actions" variant="outlined"', 'Rascunho') + t('button', 'slot="actions"', 'Salvar');

      // Tabela: 40 linhas com seleção, 5 colunas de texto e 2 ações.
      var table = t('row', '', t('text', 'width="48" size="label"', '') + t('text', 'width="90" size="label"', 'Código') +
        t('text', 'grow size="label"', 'Cliente') + t('text', 'width="130" size="label"', 'Cidade') +
        t('text', 'width="100" size="label"', 'Situação') + t('text', 'width="100" size="label"', 'Valor') +
        t('text', 'width="170" size="label"', 'Ações'));
      for (r = 0; r < 40; r++) {
        table += t('row', '', t('checkbox', 'width="48" aria-label="Selecionar"' + (r % 5 ? '' : ' checked'), '') +
          t('text', 'width="90"', 'PED-' + (1000 + b * 40 + r)) + t('text', 'grow', 'Cliente ' + (r + 1) + ' Comércio Ltda') +
          t('text', 'width="130"', CITIES[r % 8]) + t('text', 'width="100"', STATUS[r % 4]) +
          t('text', 'width="100"', 'R$ ' + (r * 137 % 9000 + 100) + ',00') +
          t('row', 'width="170" gap="0"', t('button', 'variant="text"', 'Abrir') + t('button', 'variant="text"', 'Excluir')));
      }

      // Grade: 6 linhas de 4 cartões.
      var grid = '';
      for (r = 0; r < 6; r++) {
        var cards = '';
        for (c = 0; c < 4; c++) {
          i = r * 4 + c + 1;
          cards += t('card', 'grow', t('text', 'slot="title" size="title"', 'Projeto ' + i) +
            t('text', '', 'Entrega prevista para a semana ' + (i % 12 + 1) + ', com ' + (i * 3) + ' tarefas abertas.') +
            t('checkbox', (i % 3 ? '' : 'checked'), 'Acompanhar') +
            t('button', 'slot="actions" variant="text"', 'Detalhes') +
            t('button', 'slot="actions" variant="outlined"', 'Abrir'));
        }
        grid += t('row', 'align="start"', cards);
      }

      var lists = t('row', 'align="start"',
        t('virtual-list', 'grow count="10000" item-height="48" height="480" aria-label="Registros"') +
        t('virtual-list', 'grow count="10000" item-height="48" height="480" aria-label="Eventos"'));

      html += t('row', 'align="start" gap="16"',
        t('column', 'grow', t('card', '', form) + t('column', 'gap="0"', table)) +
        t('column', 'grow', lists + grid));
    }
    return html;
  };

  window.wireLists = function (p) {
    document.addEventListener('uui-range', function (e) {
      var list = e.target, range = e.detail, have = {}, index;
      var items = list.querySelectorAll(p + 'list-item');
      for (var i = 0; i < items.length; i++) {
        index = +items[i].getAttribute('index');
        if (index < range.start || index >= range.end) items[i].remove(); else have[index] = true;
      }
      var html = '';
      for (index = range.start; index < range.end; index++) {
        if (have[index]) continue;
        html += '<' + p + 'list-item index="' + index + '"><' + p + 'checkbox' + (index % 4 ? '' : ' checked') +
          '>Registro ' + (index + 1) + '</' + p + 'checkbox><' + p + 'text grow>' + CITIES[index % 8] + ' · ' +
          STATUS[index % 4] + '</' + p + 'text><' + p + 'button variant="text">Abrir</' + p + 'button></' + p + 'list-item>';
      }
      if (html) list.insertAdjacentHTML('beforeend', html);
    });
  };
})();
