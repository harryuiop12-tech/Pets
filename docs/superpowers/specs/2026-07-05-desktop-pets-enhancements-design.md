# Desktop Pets Enhancements — Design

## Objetivo

Aplicar o conjunto de aprimoramentos aprovados para tornar os executáveis
autônomos mais fáceis de baixar, diagnosticar, configurar, reconhecer e usar,
mantendo a premissa principal: nenhum pacote deve exigir instalação,
administrador, serviço, internet obrigatória, runtime externo ou Códex aberto.

O escopo cobre:

- pacotes ZIP prontos para download;
- melhorias do auxiliar `AdicionarTodosOsPets.exe`;
- ícones e preparação para assinatura;
- menu `Sobre / Ajuda`;
- verificação de integridade;
- configurador portátil;
- estados comportamentais extras;
- documentação, checksums e links da home do GitHub.

## Restrições

1. A branch de destino continua sendo `main`.
2. O app continua nativo Windows/Rust/Win32; não entra Electron, WebView ou
   framework pesado.
3. Os auxiliares continuam portáteis e devem ficar na mesma pasta da edição
   enquanto rodam.
4. O verificador e o configurador não podem escrever fora da pasta da edição.
5. O auxiliar `AdicionarTodosOsPets.exe` pode ler `.codex\pets`, mas não pode
   modificá-la.
6. Assinatura Authenticode real não será feita sem certificado externo. O
   trabalho implementável é preparar script/documentação para assinatura
   opcional quando um certificado existir.
7. A edição Pico deve continuar a menor em comportamento e dependências. Novos
   auxiliares ficam separados quando impactarem o tamanho das versões leves.

## Arquitetura geral

A solução permanece dividida em três camadas:

1. `desktop-pets/`: app Rust nativo, auxiliares, testes e empacotamento.
2. `Executar fora do Códex/`: artefatos portáteis prontos por edição.
3. raiz do repositório: ZIPs, README, checksums e documentação pública.

O empacotador `desktop-pets/build-portable.ps1` passa a ser o ponto único para
gerar:

- pastas portáteis;
- ZIPs por edição;
- ZIP do auxiliar opcional;
- checksums SHA-256 dos artefatos;
- documentação copiada para cada pasta.

## Pacotes ZIP prontos

Serão gerados na raiz do repositório:

```text
DesktopPets-Normal.zip
DesktopPets-Micro.zip
DesktopPets-Nano.zip
DesktopPets-Pico.zip
DesktopPets-Auxiliar-Todos-os-Pets.zip
```

Cada ZIP contém exatamente a pasta necessária para o usuário extrair e executar
direto. O conteúdo interno preserva os nomes das pastas:

```text
Normal/
Micro/
Nano/
Pico/
Auxiliar opcional - Todos os Pets/
```

O `README.md` terá links diretos para esses ZIPs no topo. Os checksums desses
arquivos entram em `CHECKSUMS-SHA256.txt` junto dos demais artefatos existentes.

## Melhorias no `AdicionarTodosOsPets.exe`

O auxiliar ganha:

- modo normal com MessageBox final;
- modo silencioso por `--silent` ou `DESKTOP_PETS_HELPER_SILENT=1`;
- relatório detalhado em texto com:
  - pets adicionados do catálogo embutido;
  - pets adicionados de `.codex\pets`;
  - pets já existentes ignorados;
  - pets inválidos ignorados;
  - destino usado;
  - status da fonte Codex;
- opção de salvar relatório automaticamente em
  `relatorio-adicionar-todos-os-pets.txt` quando rodar em modo silencioso;
- mensagens de erro mantendo a proteção de destino: só escreve na pasta da
  edição onde o `.exe` está.

O relatório detalhado exige que o núcleo de instalação carregue nomes/IDs por
item e não apenas contadores. Duplicatas continuam sem overwrite.

## Ícones

O pacote terá arquivos `.ico` próprios para:

- Normal;
- Micro;
- Nano;
- Pico;
- Adicionar Todos os Pets;
- Verificador de Integridade;
- Configurador.

Quando o toolchain local permitir recursos Windows no Rust, o build embutirá os
ícones nos `.exe`. Caso a ferramenta de recurso não esteja disponível, os ícones
ficam copiados ao lado dos executáveis e o build emite aviso documentado sem
falhar.

Os ícones devem ser simples, pequenos e rastreáveis no repositório em:

```text
desktop-pets/package-assets/icons/
```

## Preparação para assinatura

Será adicionado um script opcional:

```text
desktop-pets/sign-portable.ps1
```

Ele aceita um certificado local ou thumbprint e assina os `.exe`/`.zip` quando
o certificado existir. Sem certificado, o script falha com mensagem clara e
nenhum arquivo é alterado.

A documentação explica que o repositório não está assinado por padrão e que
SmartScreen pode avisar ao baixar executáveis novos.

## Menu `Sobre / Ajuda`

O menu de clique direito do pet ganha um item:

```text
Sobre / Ajuda
```

A janela mostra:

- nome da edição;
- versão do app;
- pasta da edição;
- pasta `pets`;
- quantidade de pets válidos;
- pet atual;
- tamanho atual;
- modo de movimento atual;
- atalhos principais;
- aviso de portabilidade: manter `.exe`, `config.json` e `pets` juntos.

O texto deve ser curto o bastante para MessageBox nativo.

## Verificador de integridade

Novo auxiliar:

```text
VerificarIntegridadePets.exe
```

Ele roda na mesma pasta de uma edição e valida:

- presença de um executável reconhecido da edição;
- presença de `config.json`;
- parse de `config.json`;
- presença/criação segura de `pets`;
- cada pet com `pet.json`;
- cada `spritesheetPath` relativo e seguro;
- spritesheet existente;
- atlas carregável e compatível;
- presença do `rainbow-hope`.

Saída:

- modo normal: MessageBox resumindo OK/avisos/erros;
- modo `--silent`: exit code e relatório em stdout;
- sempre gera `relatorio-integridade-pets.txt` ao encontrar problemas.

Ele não modifica a biblioteca, exceto se for necessário criar um relatório na
própria pasta da edição.

## Configurador portátil

Novo auxiliar:

```text
ConfigurarDesktopPets.exe
```

Ele edita somente o `config.json` da pasta onde está, após detectar a edição.
Para manter a implementação nativa e simples, a primeira versão será guiada por
MessageBox/menus simples e aceitará também argumentos para automação.

Funcionalidades:

- listar pets instalados e definir o pet inicial;
- definir tamanho padrão entre os presets existentes;
- definir modo de movimento quando a edição suporta movimento;
- definir política de restauração quando a edição suporta startup;
- resetar `config.json` para padrão seguro com Rainbow Hope;
- salvar backup `config.backup-<timestamp>.json` antes de alterações.

As versões leves continuam podendo receber o configurador pela pasta opcional
de auxiliares, sem embuti-lo diretamente em Micro/Nano/Pico.

## Estados comportamentais extras

Serão adicionados estados lógicos novos usando animações já existentes no atlas,
sem exigir novos frames:

- `IdleResting`: quando o computador fica estável/ocioso por tempo prolongado,
  usa `Waiting`;
- `Startled`: quando CPU ou memória sobem rápido em relação à linha de base,
  usa `Jumping`;
- `Celebrating`: quando pressão cai bastante após período ocupado/exausto,
  usa `Waving`;
- `Curious`: evento aleatório em estado calmo/focado, usa `Review`;
- `Tired`: pressão alta sustentada antes de exaustão absoluta, usa `Failed` de
  forma intermitente.

O enum público `Mood` pode crescer, mas a matriz de compatibilidade das edições
continua igual. A Pico mantém menor frequência de atualização e só reflete os
estados quando a medição de recursos ocorrer.

## Configuração e persistência

`config.json` mantém compatibilidade com o schema atual. Novos campos só podem
ser opcionais com defaults seguros. O configurador salva via `save_atomic` e
cria backup antes de mudanças destrutivas.

## Distribuição

Normal inclui:

- `DesktopPets.exe`;
- `AdicionarTodosOsPets.exe`;
- `VerificarIntegridadePets.exe`;
- `ConfigurarDesktopPets.exe`;
- documentação;
- `pets/rainbow-hope`.

Leves continuam pequenas:

- Micro/Nano/Pico não embutem os novos auxiliares diretamente;
- os auxiliares ficam em uma pasta opcional:

```text
Executar fora do Códex/Leves/Auxiliares opcionais/
```

A pasta opcional inclui:

- `AdicionarTodosOsPets.exe`;
- `VerificarIntegridadePets.exe`;
- `ConfigurarDesktopPets.exe`;
- instruções dos auxiliares.

Para manter compatibilidade com o caminho já publicado, a pasta antiga
`Auxiliar opcional - Todos os Pets` continua existindo ou vira cópia compatível
com instrução apontando para `Auxiliares opcionais`.

## Documentação

Atualizar:

- `README.md`: links diretos para ZIPs e explicação resumida;
- `Executar fora do Códex/LEIA-ME.txt`;
- `DIFERENCAS-ENTRE-EDICOES.txt`;
- `LEIA-ME-AUXILIAR.txt`;
- novo `LEIA-ME-AUXILIARES.txt`;
- `CHECKSUMS-SHA256.txt`;
- instrução de assinatura opcional.

A documentação deve deixar claro:

- ZIP não é instalador;
- extrair e executar;
- manter arquivos juntos;
- auxiliares são opcionais;
- assinatura real depende de certificado.

## Testes

Automatizados:

- contrato de layout dos ZIPs;
- contrato de checksums;
- contrato de docs com links diretos;
- testes do relatório detalhado do `AdicionarTodosOsPets`;
- testes do modo silencioso;
- testes do verificador com biblioteca válida, pet inválido e destino errado;
- testes do configurador com backup e alterações seguras;
- testes dos novos estados do `MoodEngine`;
- smoke de execução dos `.exe` principais;
- smoke do auxiliar com fonte Codex sintética;
- smoke do verificador em pacote temporário.

Manuais/semiautomáticos:

- confirmar que ZIPs extraem e executam;
- confirmar MessageBoxes dos auxiliares;
- confirmar ícones quando o build conseguir embutir recurso.

## Critérios de aceitação

O trabalho está completo quando:

1. Todos os ZIPs existem na raiz e extraem para pastas executáveis.
2. README tem links diretos para os ZIPs.
3. Checksums incluem os ZIPs e executáveis relevantes.
4. `AdicionarTodosOsPets.exe` tem modo silencioso e relatório detalhado.
5. `VerificarIntegridadePets.exe` funciona em modo normal e silencioso.
6. `ConfigurarDesktopPets.exe` altera `config.json` com backup e validação.
7. Menu do pet mostra `Sobre / Ajuda`.
8. Estados comportamentais extras têm testes e funcionam sem novos frames.
9. Ícones estão presentes e, se possível, embutidos nos executáveis.
10. Script de assinatura opcional existe e documenta a necessidade de
    certificado.
11. `desktop-pets/build-portable.ps1` passa com release build, fmt, clippy e
    testes.
12. Smoke dos executáveis passa.
13. Tudo fica commitado e enviado para `main`.

