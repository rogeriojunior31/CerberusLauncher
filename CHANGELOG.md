# Novidades

## 0.13.0 — 20 emuladores, todos os consoles e em espanhol

Baixe `Cerberus-Launcher_0.13.0_x64-setup.exe` em Assets e instale, ou use **Nova versão** no próprio Cerberus. Quem já tem a 0.12.0 pode instalar por cima: biblioteca, saves, conquistas e configurações continuam.

### Em espanhol

- **O Cerberus fala espanhol.** A escolha aparece já na configuração da primeira abertura e em Configurações › Idioma, e o automático usa espanhol quando o Windows está em espanhol. Datas e números seguem o idioma, e as lojas (Steam, Epic, Xbox), as conquistas e a Wikipédia respondem em espanhol quando têm o texto.

### Mais seguro para os seus dados

- **Saves:** uma pasta de saves que não pode ser lida (sem permissão, em uso, drive de rede fora do ar) agora para o desinstalar, o atualizar e o trazer da nuvem, em vez de ser tratada como vazia. Antes, o backup "dava certo" sem os saves, e a nuvem podia ser trazida por cima dos seus.
- Uma restauração interrompida (o app fechado ou o PC desligado no meio) devolve o save ao lugar na próxima vez. Atalhos e junções dentro da pasta de saves não são seguidos.
- **Restaurar um backup substitui os saves**, como o botão promete: um slot criado depois do backup sai (ele fica na cópia feita antes de restaurar). Pastas com arquivos do jogo, ou a pasta inteira do jogo, nunca perdem arquivos numa restauração.
- **Nuvem:** cópias pela metade deixadas na pasta sincronizada são apagadas; trocar a pasta da nuvem não espera mais o envio terminar.
- **Tokens e chaves** (Steam, RetroAchievements, SteamGridDB, Epic e Xbox) ficam cifrados para a sua conta do Windows no `settings.json` e na cópia `.bak`. Uma cópia do arquivo em outro PC não serve para entrar nas suas contas. Voltar para uma versão anterior pede para entrar de novo.
- **Saves do RPCS3, do Cemu e do Xenia** agora têm backup, como os dos outros emuladores: os saves dos jogos de PS3, Wii U e Xbox 360 são copiados quando o jogo fecha, sem firmware, atualizações nem DLC. O xemu, que guarda os saves dentro da imagem do HD, aparece em Saves com o aviso de que ainda não é copiado, em vez de sumir.
- **Contas Epic e Xbox:** **Sair não apaga mais as conquistas** da conta. Elas saem do hub e voltam quando você entra de novo. As conquistas ficam guardadas pelo id da conta, e não pelo nome: trocar o gamertag ou o nome na Epic não duplica nem perde nada. Entrar com outra conta nunca mostra, nem por um instante, os jogos da anterior.
- **DLSS:** depois que o jogo traz uma DLL mais nova (atualização ou verificação de arquivos), "Voltar à original" não instala mais a antiga por cima.
- **RetroArch:** os arquivos de sistema de um núcleo não substituem mais uma BIOS ou um arquivo seu que já esteja na pasta `system`.

### Downloads

- Um download que para de receber dados por 45 segundos tenta de novo sozinho, de onde parou, em vez de ficar parado por horas. Vale para recomps, mods e a atualização do app.
- Um erro num repositório do GitHub não pausa mais as atualizações de todos os outros recomps.
- Arquivos com nomes perigosos no Windows (`CON`, `arquivo:fluxo`) ou maiores do que dizem são recusados antes de extrair qualquer coisa.

### Emulação

- **Mais 12 emuladores, das páginas oficiais**, que instalam com um clique em Configurações › Emulação ou usam o que você já tem no PC:
  - mGBA (Game Boy, Color e Advance), melonDS (Nintendo DS), Azahar (Nintendo 3DS) e Flycast (Dreamcast);
  - RMG e gopher64 (Nintendo 64), Snes9x (Super Nintendo), Mesen (NES, SNES, Game Boy, Master System, Game Gear e PC Engine) e ares (do NES ao N64, Mega Drive, 32X e Sega CD);
  - shadPS4 (PlayStation 4), Vita3K (PS Vita) e MAME (arcade).
- Os jogos de DS, 3DS, Dreamcast, Saturn, PC Engine, 32X, Sega CD, PS4, PS Vita e arcade, que antes não abriam, agora jogam. Nos outros consoles dá para trocar o RetroArch pelo emulador que você preferir.
- **O RetroArch também joga DS, 32X, PC Engine, Dreamcast, Saturn e arcade**, com os núcleos melonDS DS, PicoDrive, Beetle PCE Fast, Flycast, Yabause e FinalBurn Neo, instalados em Configurações › Emulação. Se o RetroArch ainda não tem o núcleo e você já tem um emulador para o console, o Cerberus abre o jogo nesse emulador.
- **Jogos guardados em pasta** (PS3 sem ISO, PS4 e Vita) aparecem com o nome do jogo, lido do próprio jogo. Atualizações e DLCs ficam de fora.
- **Fotos dos consoles novos** em Configurações › Emulação: PS4, PS Vita, Dreamcast, Saturn, Sega CD, 32X, PC Engine e um gabinete de arcade. As capas de Sega CD, PC Engine, PS3, PS4, Vita e Wii U também vêm do libretro.
- As conquistas de jogos de PC Engine, Sega CD e arcade aparecem na página do jogo.
- **Os emuladores novos com os mesmos recursos dos antigos:**
  - **Backup dos saves** depois de jogar, e restauração em Saves: RMG, Snes9x, Mesen, gopher64, mGBA, melonDS e ares (os três quando instalados pelo Cerberus, que guarda os saves numa pasta deles em vez de ao lado de cada jogo; numa cópia sua, quando você escolheu uma pasta de saves nela), Flycast (cartões de memória e estados, sem a BIOS), Azahar (só os saves de cada jogo, sem os jogos instalados), shadPS4, Vita3K e MAME.
  - **Jogos das pastas que o emulador já conhece:** Flycast, Azahar, RMG e shadPS4, além dos jogos instalados no Vita3K.
  - **RetroAchievements no Flycast:** entra com a sua conta vinculada, e as conquistas aparecem no Cerberus na hora.
  - **Firmware do PS Vita:** o Vita3K instala o seu PSVUPDAT.PUP pelo próprio Cerberus, como o RPCS3 faz com o do PS3.
  - **Ícones** de todos os emuladores, tirados dos projetos.
  - Emuladores sem backup conhecido não deixam mais um erro no histórico depois de cada partida.
- **Outro emulador:** em cada console de Configurações › Emulação dá para escolher qualquer programa que você já usa e dizer como ele recebe o jogo (`{rom}` é o caminho). O tempo de jogo e o histórico contam como nos outros.
- Arquivos `.gdi` são reconhecidos como Dreamcast, e `.pce` como PC Engine, em qualquer pasta. Pedido na [issue #27](https://github.com/rogeriojunior31/CerberusLauncher/issues/27).

### Recomps

- **12 recomps novos no catálogo**, com os builds de Windows conferidos. Recomps recusados não voltam mais a aparecer como candidatos.

### Biblioteca

- O mesmo jogo em duas lojas vira um card só também com acentos, "&" e "The" no nome ("Pokémon"/"Pokemon", "Ratchet & Clank"/"Ratchet and Clank", "The Witcher 3"/"Witcher 3").
- Ferramentas da Steam (Source SDK, SteamVR, Proton, runtimes do Linux, servidores dedicados) não aparecem mais como jogos.
- **Disco desconectado:** um jogo da Steam, da Epic ou do app Xbox instalado num disco externo ou de rede que não está conectado continua na Biblioteca, em cinza, com o aviso "disco desconectado", em vez de sumir ou aparecer como **Instalar**. O botão **Tentar de novo** confere outra vez e diz qual disco falta. Recomps e jogos adicionados à mão também dizem qual disco falta.

## 0.12.0 — todas as lojas, conquistas de tudo e mais estável

Baixe `Cerberus-Launcher_0.12.0_x64-setup.exe` em Assets e instale. Quem já tem a 0.11.0 pode instalar por cima: biblioteca, saves, conquistas e configurações continuam.

### Mais estável

Uma revisão completa do app, área por área, antes desta versão:

- **Saves:** um recomp reinstalado (ou num PC novo) traz os saves da nuvem em vez de abrir vazio; se a pasta da nuvem não puder ser conferida, os saves desta partida não sobem por cima dos do outro PC; a limpeza da pasta da nuvem nunca apaga a cópia que acabou de subir.
- **Recomps:** instalar de novo numa pasta que ficou no PC (com saves, mods e configurações) nunca mais apaga essa pasta; atualizar uma instalação feita pela 0.11.0 mantém as configurações que você mudou (a nova fica ao lado, como `.cerberus-new`).
- **Conquistas:** abrir a página de um jogo da Steam compartilhado, demo ou com a Steam ocupada nunca mais tira conquistas; jogos da Epic continuam atualizando depois da primeira partida; restaurar uma cópia dos dados traz as revogadas e a data da primeira platina.
- **Cópia dos dados:** restaurar mantém as horas jogadas depois da cópia e os jogos adicionados depois dela; se algo falhar no meio, tudo volta como estava.
- **Lojas:** sem internet, a biblioteca não fica se atualizando sem parar; **Abrir pasta do jogo** funciona com Steam, Epic e Xbox; um jogo da Steam baixando atualização continua instalado; uma falha no catálogo da Epic não some com seus jogos.
- **Big Picture:** voltar de um jogo mantém os filtros da Biblioteca e do Descobrir; Downloads mostra também os jogos das suas listas; telas vazias dizem o que está acontecendo.

### Recomps opcionais

- **O catálogo de recomps pode ser desligado**, no primeiro uso ("Só a minha biblioteca") ou em **Configurações → Catálogo e fontes**. Desligado, o Descobrir, o Início e o Big Picture deixam de mostrar recomps; os que você já instalou continuam na Biblioteca, com atualizações.

### Lojas e contas

- **App Xbox, conta Microsoft e conta Epic:** os jogos que você tem aparecem mesmo sem estar instalados. O **PC Game Pass** só aparece se você ligar (é para quem assina), do catálogo da região do seu Windows.
- **O mesmo jogo em duas lojas** é um card só, com os logos das duas; na página, você escolhe por qual loja instalar ou jogar. Nomes como "Standard Edition", "(PC)" e "III" contra "3" já não duplicam jogos.
- **DLCs** que você tem aparecem na página do jogo; DLCs do app Xbox não aparecem mais como jogos.
- **Desinstalar e verificar pela loja**, no Gerenciar e no menu **…**, com um segundo clique para confirmar. Instalar ou desinstalar pela loja aparece na Biblioteca em segundos.
- Sem a Epic instalada, **Instalar** abre a página para baixá-la; nenhum botão abre mais um link vazio.
- Entrar na Epic e na Microsoft ficou mais estável: uma sessão só por conta, e só um acesso revogado pede para entrar de novo.
- O logo volta a aparecer na barra de tarefas.

### Conquistas

- **Xbox e Epic** no hub, com a página de cada jogo; as do Xbox e da Epic aparecem logo depois de fechar o jogo.
- **Próximas** e **Mais raras** com Steam e RetroAchievements também.
- Cada conta diz quando atualizou; **Atualizar** consulta de novo.
- **Platinado antes do DLC:** um jogo que chegou a 100% continua platinado quando uma DLC traz conquistas novas.
- Conquistas que a loja tirou ficam à parte, em **Revogadas**.
- A cópia dos seus dados leva as conquistas, e restaurar junta em vez de trocar.

### Big Picture Mode

- Aba **Não instalados**, que instala pela loja com o **A**; logos das lojas nas capas; jogos do Xbox e da Epic com descrição e conquistas; a tela de conquistas atualiza as contas.

### Mais leve

- A Descoberta não carrega mais as listas das fontes inteiras: elas são buscadas pelo app, uma página por vez, em **Jogos das suas listas**.
- Menos consultas às lojas a cada sincronização.
- O Cerberus abre mais rápido: a primeira tela aparece em cerca de 0,6 s, antes 1,5 s.

## 0.11.0 — conquistas, Novidades e do seu jeito

### Idiomas

- O Cerberus agora fala **inglês** e **português do Brasil**: segue o idioma do Windows, ou você escolhe na primeira tela e em **Configurações → Aparência → Idioma**.
- Mensagens, erros, histórico e o catálogo aparecem no idioma escolhido, com datas no formato de cada um.
- Documentação completa em `docs/` e README em inglês e português.

### Início, menu lateral e Novidades

- Banner com o logo do jogo, sua última sessão, tempo total e conquistas; botão **Jogar** na própria capa; fileira de Favoritos.
- Menu lateral com **Prontos para jogar**: os jogos que dá para abrir agora, com filtro. Embaixo, **+** (adicionar jogo), Big Picture e Configurações.
- **Novidades** mostra os anúncios dos desenvolvedores dos seus jogos da Steam, além das atualizações e da atividade recente.

### Biblioteca e Descobrir

- Jogos da sua conta Steam que não estão instalados, com **Instalar**.
- Situação, nota e anotações de cada jogo, e jogo aleatório.
- Barra de conquistas na capa; a 100% o jogo vira **Platinado**.
- Descobrir com filtro por gênero e pelo que o recomp traz (controle, conquistas, multijogador, tela larga, mods).

### Conquistas

- Hub com Steam e RetroAchievements: platinados, perto dos 100%, últimas desbloqueadas e a lista de cada jogo com raridade.
- Aviso por cima do jogo quando uma conquista cai, no canto que você escolher.
- Chave opcional da Web API da Steam para a conta inteira.

### Página do jogo, Downloads e Saves

- Dados da loja da Steam, galeria com trailers, gráfico de jogatina e coluna lateral.
- Downloads em seções, limite de velocidade e mais devagar enquanto você joga.
- Saves com status de cada jogo, nuvem e histórico na própria página.

### Big Picture Mode

- Página de jogo completa, filtros na Biblioteca, gêneros no Descobrir e aba de Conquistas com a lista de cada jogo.
- O jogo aberto aparece no topo, e os avisos aparecem no tamanho da TV.

### Configurações

- Busca: digite parte do nome e vá direto para a opção.
- **Aparência:** tema Escuro ou Preto (OLED), cinco cores de destaque e tamanho da janela (90% a 125%).
- **Durante o jogo**, **Notificações**, **Controles** e **Epic Games**.
- **Armazenamento:** copiar os seus dados num `.zip` (sem chaves nem senhas) e restaurar de uma cópia.
- Configuração inicial começa pelo idioma e termina mostrando o que o Cerberus achou no PC.
- O próprio Cerberus avisa quando tem versão nova.

## 0.10.0 — primeira versão para Windows

Primeira versão com instalador. Baixe `Cerberus-Launcher_0.10.0_x64-setup.exe` em Assets e instale.

### Instalação

- Instalador em português. Instala só para o seu usuário, sem pedir administrador.
- Cria atalho no Menu Iniciar e, se você quiser, na área de trabalho.
- Pode abrir o Cerberus ao terminar. Na primeira abertura aparece a configuração guiada: como você joga, pastas de ROMs, onde instalar e saves na nuvem.
- Instala o WebView2 da Microsoft se o PC não tiver.
- O Windows pode mostrar o aviso do SmartScreen: o instalador ainda não é assinado.
  Clique em "Mais informações" e depois em "Executar assim mesmo".
- Ao desinstalar, seus dados ficam, a menos que você marque para apagar. Os dados são a biblioteca, os saves, os backups e os recomps baixados.

### Biblioteca

- Jogos da Steam e da Epic aparecem sozinhos, e você pode adicionar qualquer `.exe`.
- Abas Todos, Favoritos, Coleções, Recomps, PC e Clássicos, e jogos ocultos.
- Arte de qualquer jogo pelo SteamGridDB ou de um arquivo seu.
- Tempo de jogo, última vez jogado e histórico de cada jogo, inclusive dos jogos da Steam e da Epic.
- Botão direito numa capa abre um menu com jogar, favoritar, coleções, ocultar e mais.

### Recomps

- Catálogo próprio com 117 jogos, mais o catálogo do recomplauncher.com, que é opcional e vem ligado.
- Os recomps vêm direto do GitHub, GitLab ou Forgejo de cada projeto, com conferência do arquivo.
- O download pausa e continua.
- Atualizações com backup dos saves antes.
- Ações na aba Gerenciar: reparar a instalação, mover para outro disco ou trazer recomps que você já tinha instalado.
- Easy Setup entrega a sua cópia do jogo ao recomp. Funciona com pasta, ISO, imagem de Xbox e Xbox 360, e agora também CHD e CSO.
- Mods do Thunderstore e do GameBanana, inclusive Unleashed e Marathon Recompiled.

### Saves

- Backup depois de cada partida, antes de atualizar e antes de desinstalar. Os dez backups mais recentes ficam guardados.
- Saves na nuvem por uma pasta sincronizada (OneDrive, Google Drive, Dropbox).

### Durante o jogo

- **F12** tira foto só da janela do jogo. As fotos ficam na aba Fotos da página do jogo.
- **Ctrl+F12**, ou **View+Menu** no controle, abre um menu por cima do jogo. Ele mostra o tempo de jogo e tem tirar foto, abrir no Cerberus e fechar o jogo.
- Filtros visuais (Nítido, Cores vivas, CRT, Filme) pelo ReShade.
- Jogo que fecha com erro tem o motivo explicado: DLL faltando, Visual C++ antigo ou travamento.

### Clássicos

- Suas ROMs pelo RetroArch, que o Cerberus instala numa pasta própria. Funciona com N64, PlayStation 1 e 2, PSP, GameCube, Wii e mais.
- Jogos com vários discos aparecem como um jogo só, e a troca de disco fica no menu do RetroArch.
- Conquistas do RetroAchievements com aviso na hora. A senha nunca fica guardada.

### Big Picture Mode

- Tela de TV com controle, teclado ou mouse: abas, página do jogo, downloads e configurações.
- Abre no monitor que você escolher.

### Mais

- Adicionar jogos à Steam e criar atalho na área de trabalho.
- Ver e trocar a versão do DLSS de um jogo com uma DLL que você já tem, com volta à original.
- Configurações › Seu PC confere o Visual C++ e o DirectX antigo.
- Bandeja do Windows, abrir com o Windows e avisos do Windows.
