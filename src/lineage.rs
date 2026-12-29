//! Where every ship stands on the tree of its nation, what it came from and the story it is
//! told with. Prices and ownership live in `career`; the drawing is in `view::tree`.

use crate::sim::spec::{Faction, ShipClass};
use ShipClass as C;

/// Columns and rows of the board.
pub const COLUMNS: usize = 7;
pub const ROWS: usize = 12;

/// Stretch of history that covers some rows of the board.
#[derive(Debug, Clone, Copy)]
pub struct Era {
    pub name: &'static str,
    pub from: u16,
    pub until: u16,
    /// First row it covers.
    pub row: usize,
}

/// One ship on the board.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub class: ShipClass,
    pub column: usize,
    pub row: usize,
    /// Ships that lead here; having any of them is enough.
    pub parents: &'static [ShipClass],
    /// Year it entered service.
    pub year: u16,
    pub story: &'static str,
}

const fn at(
    class: ShipClass,
    column: usize,
    row: usize,
    parents: &'static [ShipClass],
    year: u16,
    story: &'static str,
) -> Place {
    Place {
        class,
        column,
        row,
        parents,
        year,
        story,
    }
}

const fn era(name: &'static str, from: u16, until: u16, row: usize) -> Era {
    Era {
        name,
        from,
        until,
        row,
    }
}

/// The Coalition builds by programme: orderly lines, one hull growing out of another.
const EARTH_ERAS: [Era; 6] = [
    era("Patrulha dos estreitos", 2291, 2303, 0),
    era("Guerra das tarifas", 2304, 2318, 2),
    era("Primeira frota de linha", 2319, 2333, 4),
    era("Corrida dos couraçados", 2334, 2349, 6),
    era("Esquadra do oceano", 2350, 2368, 8),
    era("Programa Pantalassa", 2369, 2384, 10),
];

static EARTH: [Place; 55] = [
    at(
        C::Gibraltar,
        3,
        0,
        &[],
        2291,
        "Foi a primeira corveta desenhada para levar tiro, e o escudo de proa veio de um rebocador de gelo.",
    ),
    at(
        C::Bering,
        0,
        0,
        &[],
        2293,
        "Patrulhava as rotas da Lua quando ninguém ainda falava em guerra.",
    ),
    at(
        C::Kiel,
        6,
        1,
        &[],
        2297,
        "Saiu às pressas para tomar entrepostos. O estaleiro caprichou no escudo e economizou no tanque.",
    ),
    at(
        C::Baltic,
        3,
        1,
        &[C::Gibraltar],
        2298,
        "Uma Gibraltar mais larga que fechou dois portos inteiros só com minas.",
    ),
    at(
        C::Dover,
        0,
        1,
        &[C::Bering],
        2299,
        "A proa em quilha desvia os fragmentos que iriam para o comboio atrás dela.",
    ),
    at(
        C::Palk,
        2,
        1,
        &[C::Gibraltar],
        2300,
        "A Coalizão comprou o projeto de contrabandistas em um leilão e o copiou em série.",
    ),
    at(
        C::Bass,
        4,
        1,
        &[C::Gibraltar],
        2302,
        "Alguém prendeu um canhão de cruzador no menor casco que aguentava o coice.",
    ),
    at(
        C::Aegean,
        3,
        2,
        &[C::Baltic],
        2305,
        "Quase tudo o que a Coalizão construiu depois saiu deste molde.",
    ),
    at(
        C::Skagerrak,
        0,
        2,
        &[C::Dover],
        2306,
        "O mastro de radar enxerga os mísseis a tempo de avisar a frota inteira.",
    ),
    at(
        C::Corinth,
        2,
        2,
        &[C::Palk],
        2307,
        "Um tambor de lançadores tomou o lugar da railgun pesada. Os capitães reclamaram até a primeira salva.",
    ),
    at(
        C::Torres,
        4,
        2,
        &[C::Bass],
        2309,
        "Concentra quatro railguns na proa e não tem nenhuma virada para os lados.",
    ),
    at(
        C::Dardanelles,
        6,
        2,
        &[C::Kiel],
        2310,
        "As placas do costado se soltam de propósito, e o segundo tiro só encontra o vazio.",
    ),
    at(
        C::Ionian,
        3,
        3,
        &[C::Aegean],
        2313,
        "Serviu em todos os lados do bloqueio de Lagrange e voltou de todos.",
    ),
    at(
        C::Cook,
        1,
        3,
        &[C::Skagerrak],
        2314,
        "Passa quase um ano fora com os dois tanques cheios e já mapeou metade do Cinturão.",
    ),
    at(
        C::Magellan,
        2,
        3,
        &[C::Corinth],
        2315,
        "Os mísseis viajam em caixas que o porto troca inteiras, vazias por cheias.",
    ),
    at(
        C::Bosporus,
        4,
        3,
        &[C::Torres],
        2316,
        "Venceu um cruzador em 2317 com a torre que fica entre os seus dois cascos.",
    ),
    at(
        C::Suez,
        6,
        3,
        &[C::Dardanelles],
        2318,
        "Costuma chegar antes das outras e abrir caminho com foguetes.",
    ),
    at(
        C::Hormuz,
        0,
        4,
        &[C::Skagerrak],
        2320,
        "O escudo no meio do casco protege os flancos enquanto ela semeia minas.",
    ),
    at(
        C::Bahama,
        2,
        4,
        &[C::Magellan],
        2322,
        "Era uma barcaça civil. A marinha pendurou quatro paióis do lado de fora, longe da tripulação.",
    ),
    at(
        C::Drake,
        4,
        4,
        &[C::Bosporus],
        2323,
        "O cano corre de ponta a ponta do casco e obrigou os tanques a subir para o convés.",
    ),
    at(
        C::Panama,
        5,
        4,
        &[C::Suez, C::Bosporus],
        2325,
        "A proa é uma eclusa com duas folhas de blindagem que só se abrem na manutenção.",
    ),
    at(
        C::Adriatic,
        3,
        5,
        &[C::Ionian],
        2326,
        "É o cruzador que todo mundo desenha quando alguém pede o desenho de um cruzador.",
    ),
    at(
        C::Malacca,
        0,
        5,
        &[C::Hormuz],
        2327,
        "Levou o primeiro laser de defesa que funcionou fora de um laboratório.",
    ),
    at(
        C::Andaman,
        1,
        5,
        &[C::Cook, C::Magellan],
        2329,
        "Se um dos cascos se perde, o outro ainda alcança o paiol que os dois dividem.",
    ),
    at(
        C::Coral,
        2,
        5,
        &[C::Bahama],
        2330,
        "Carrega sessenta mísseis e fecha com minas a rota por onde foi embora.",
    ),
    at(
        C::Marmara,
        4,
        5,
        &[C::Drake],
        2331,
        "As três torres e os dois obuseiros pesavam tanto que o estaleiro reforçou a doca.",
    ),
    at(
        C::Bengal,
        6,
        5,
        &[C::Panama, C::Suez],
        2332,
        "Nenhuma placa do casco é vertical, e quase todo tiro escorrega.",
    ),
    at(
        C::Caribbean,
        3,
        6,
        &[C::Adriatic],
        2335,
        "Recebeu blindagem lateral em caixas, que o porto troca depois de cada batalha.",
    ),
    at(
        C::Caspian,
        5,
        6,
        &[C::Marmara],
        2337,
        "Os engenheiros projetaram primeiro a railgun de cerco e só depois a nave que a carrega.",
    ),
    at(
        C::Weddell,
        6,
        6,
        &[C::Bengal],
        2339,
        "Quebrou o cerco de Encélado andando de proa contra as baterias.",
    ),
    at(
        C::Arctic,
        3,
        7,
        &[C::Caribbean],
        2341,
        "Bate como um couraçado e evita, sempre que pode, receber o troco.",
    ),
    at(
        C::Sunda,
        0,
        7,
        &[C::Malacca],
        2342,
        "Nenhuma nave que ela escoltou foi perdida, graças aos dezesseis canhões em anel.",
    ),
    at(
        C::Sargasso,
        2,
        7,
        &[C::Coral, C::Andaman],
        2343,
        "Solta doze mísseis pela proa em cinco segundos.",
    ),
    at(
        C::Labrador,
        1,
        7,
        &[C::Malacca, C::Andaman],
        2345,
        "O almirantado chamou os hangares de desperdício até ver aonde os Petrels chegam.",
    ),
    at(
        C::Indian,
        4,
        7,
        &[C::Marmara, C::Caspian],
        2346,
        "Atira de distâncias em que ninguém consegue responder e não foi feita para mais nada.",
    ),
    at(
        C::Ross,
        6,
        7,
        &[C::Weddell],
        2348,
        "Os comandantes a põem na frente para que os tiros não cheguem às outras.",
    ),
    at(
        C::Tasman,
        0,
        8,
        &[C::Sunda],
        2351,
        "Quatro lasers e dezesseis canhões deixam poucos mísseis para o resto da frota se preocupar.",
    ),
    at(
        C::Pacific,
        2,
        8,
        &[C::Sargasso],
        2354,
        "Divide cento e dez mísseis em três blocos, e um incêndio não passa de um para o outro.",
    ),
    at(
        C::Austral,
        4,
        8,
        &[C::Indian, C::Arctic],
        2356,
        "As torres sobem em degraus da proa à ponte. Foi a última nave desenhada em papel.",
    ),
    at(
        C::Atlantic,
        3,
        9,
        &[C::Arctic],
        2360,
        "A esquadra leva o nome dela. Existem três, e a Coalizão não confirma onde estão.",
    ),
    at(
        C::Barents,
        6,
        9,
        &[C::Ross],
        2362,
        "Dois costados de couraçado se juntam em uma proa só para atravessar a linha inimiga.",
    ),
    at(
        C::Mediterranean,
        1,
        9,
        &[C::Labrador, C::Tasman],
        2365,
        "Desde que as catapultas dela entraram em serviço, as batalhas começam mais longe.",
    ),
    at(
        C::Hudson,
        5,
        3,
        &[C::Dardanelles],
        2316,
        "Era a doca flutuante que montava as Dardanelos. Ganhou motor e foi atrás delas.",
    ),
    at(
        C::Tyrrhenian,
        5,
        5,
        &[C::Drake],
        2333,
        "O estaleiro tirou o canhão de uma Drake e gastou a energia dele em ruído.",
    ),
    at(
        C::Celebes,
        0,
        10,
        &[C::Tasman],
        2370,
        "Seus trinta e seis canhões ficam em três anéis, e nenhum lado da nave tem menos que os outros.",
    ),
    at(
        C::Arafura,
        2,
        10,
        &[C::Pacific],
        2371,
        "Os seis silos saem inteiros da nave. O porto troca um deles em quarenta minutos.",
    ),
    at(
        C::Beaufort,
        4,
        10,
        &[C::Austral],
        2372,
        "Os artilheiros precisam de bicicletas para ir de uma torre à outra no mesmo turno.",
    ),
    at(
        C::Levantine,
        3,
        10,
        &[C::Atlantic],
        2373,
        "O almirantado pediu uma Atlântico maior e recebeu uma nave que não cabia em nenhuma doca.",
    ),
    at(
        C::Amundsen,
        6,
        10,
        &[C::Barents],
        2374,
        "Abriu caminho pelo anel de gelo de Saturno sem disparar um tiro até o outro lado.",
    ),
    at(
        C::Okhotsk,
        0,
        11,
        &[C::Celebes],
        2376,
        "A frota inteira se esconde atrás dela quando os radares contam mais de cem mísseis.",
    ),
    at(
        C::Mirovia,
        2,
        11,
        &[C::Arafura],
        2378,
        "Quatro paióis do tamanho de fragatas dividem uma espinha, e cada um tem o seu comandante.",
    ),
    at(
        C::Laptev,
        4,
        11,
        &[C::Beaufort],
        2379,
        "Os dois cascos existem só para segurar o canhão que passa entre eles.",
    ),
    at(
        C::Rheic,
        6,
        11,
        &[C::Amundsen],
        2380,
        "A tripulação do segundo muro nunca viu a do primeiro, e as duas dizem que a outra trabalha menos.",
    ),
    at(
        C::Panthalassa,
        3,
        11,
        &[C::Levantine],
        2382,
        "Leva mais de duas mil pessoas, duas padarias e a bandeira do almirante.",
    ),
    at(
        C::Biscay,
        1,
        11,
        &[C::Mediterranean],
        2384,
        "Quatro conveses de voo em cruz lançam dezesseis Petrels antes que o inimigo termine de contar.",
    ),
];

/// The Directorate thinks in schools: a pilot's ship, a sniper's ship, a ship nobody sees.
const VENUS_ERAS: [Era; 6] = [
    era("Escola de caça", 2296, 2308, 0),
    era("Doutrina do primeiro tiro", 2309, 2322, 3),
    era("Frota silenciosa", 2323, 2336, 5),
    era("Cruzadores do Comitê", 2337, 2351, 7),
    era("Capitânias", 2352, 2368, 9),
    era("Conselho das três Moiras", 2369, 2384, 10),
];

static VENUS: [Place; 55] = [
    at(
        C::Artemis,
        3,
        0,
        &[],
        2296,
        "Foi desenhada por pilotos, que apontaram todas as armas para a frente.",
    ),
    at(
        C::Sif,
        1,
        0,
        &[],
        2297,
        "Três pessoas cumprem a bordo uma única ordem: ver o inimigo e voltar para contar.",
    ),
    at(
        C::Gula,
        6,
        0,
        &[],
        2299,
        "Nasceu interceptadora, ganhou blindagem na proa e desde então não recua.",
    ),
    at(
        C::Eistla,
        3,
        1,
        &[C::Artemis],
        2301,
        "Tem o dobro do tamanho da Ártemis e metade da paciência.",
    ),
    at(
        C::Dali,
        0,
        1,
        &[C::Sif],
        2302,
        "Protegia de mísseis perdidos as cidades que flutuam nas nuvens de Vênus.",
    ),
    at(
        C::Akna,
        1,
        1,
        &[C::Sif],
        2303,
        "Nada foge dela. O que fazer depois de alcançar o alvo fica a cargo da tripulação.",
    ),
    at(
        C::Kali,
        2,
        1,
        &[C::Artemis],
        2304,
        "O projetista pôs quatro lançadores em volta de um assento e deu o trabalho por terminado.",
    ),
    at(
        C::Rusalka,
        4,
        1,
        &[C::Artemis],
        2305,
        "Um dos artilheiros dela acertou uma escotilha a doze quilômetros.",
    ),
    at(
        C::Maat,
        6,
        1,
        &[C::Gula],
        2306,
        "Entra por um flanco, solta os foguetes e sai pelo outro antes da resposta.",
    ),
    at(
        C::Thetis,
        3,
        2,
        &[C::Eistla],
        2307,
        "O Comitê encomendou quarenta e proibiu o estaleiro de mudar um parafuso.",
    ),
    at(
        C::Innini,
        2,
        2,
        &[C::Kali, C::Akna],
        2308,
        "Levou os primeiros mísseis furtivos. Os alvos pensaram que o radar estava com defeito.",
    ),
    at(
        C::Nokomis,
        4,
        2,
        &[C::Rusalka],
        2308,
        "Os engenheiros a fizeram torta para afastar a tripulação da arma.",
    ),
    at(
        C::Leda,
        1,
        3,
        &[C::Akna],
        2311,
        "Passa sem ser vista e deixa para trás minas que também quase não se veem.",
    ),
    at(
        C::Ushas,
        0,
        3,
        &[C::Dali],
        2312,
        "Cada uma das três asas cobre o ponto cego das outras duas.",
    ),
    at(
        C::Hecate,
        2,
        3,
        &[C::Innini],
        2313,
        "O casco inteiro é uma caixa de mísseis com a cabine em uma ponta e o motor na outra.",
    ),
    at(
        C::Freyja,
        4,
        3,
        &[C::Nokomis],
        2314,
        "O Diretório gostou da assimetria da Nokomis e a transformou em doutrina.",
    ),
    at(
        C::Anat,
        6,
        3,
        &[C::Maat],
        2315,
        "Os braços blindados recebem os tiros enquanto o meio responde.",
    ),
    at(
        C::Guinevere,
        3,
        4,
        &[C::Thetis],
        2317,
        "Voa com três motores e leva os lasers nas pontas das asas.",
    ),
    at(
        C::Aino,
        0,
        4,
        &[C::Ushas],
        2318,
        "Os canhões ficam em um anel que gira em torno do casco.",
    ),
    at(
        C::Lavinia,
        2,
        4,
        &[C::Hecate],
        2319,
        "Recarrega sem entrar na doca, porque os mísseis ficam presos do lado de fora.",
    ),
    at(
        C::Themis,
        5,
        4,
        &[C::Freyja],
        2320,
        "O projétil percorre cento e vinte metros de cano e chega antes do aviso.",
    ),
    at(
        C::Hathor,
        6,
        4,
        &[C::Anat],
        2321,
        "Avança de frente e se esconde atrás do disco blindado que leva entre os chifres.",
    ),
    at(
        C::Danu,
        3,
        5,
        &[C::Guinevere],
        2324,
        "É a escolha dos capitães que não conseguem escolher uma especialidade.",
    ),
    at(
        C::Niobe,
        0,
        5,
        &[C::Aino],
        2325,
        "Ataca comboios e some antes que a escolta consiga virar.",
    ),
    at(
        C::Sedna,
        1,
        5,
        &[C::Leda],
        2327,
        "O Comitê nega que ela exista e não comenta os cinquenta e seis mísseis.",
    ),
    at(
        C::Diana,
        4,
        5,
        &[C::Freyja, C::Themis],
        2329,
        "As duas barbatanas escondem a tripulação dos artilheiros inimigos.",
    ),
    at(
        C::Ozza,
        6,
        5,
        &[C::Hathor, C::Themis],
        2331,
        "As placas se sobrepõem como as de um tatu e deslizam quando ela vira.",
    ),
    at(
        C::Fortuna,
        2,
        6,
        &[C::Lavinia, C::Danu],
        2333,
        "Doze tubos em roda disparam juntos. O nome foi ideia de quem estava do lado certo deles.",
    ),
    at(
        C::Lakshmi,
        3,
        6,
        &[C::Danu],
        2334,
        "Quatro cascos cercam um quinto, e cada um continua lutando se perder os outros.",
    ),
    at(
        C::Latona,
        4,
        6,
        &[C::Diana, C::Danu],
        2335,
        "O segundo cano corrige o que o primeiro errou.",
    ),
    at(
        C::Tellus,
        2,
        7,
        &[C::Fortuna],
        2339,
        "Cada uma das três cápsulas de mísseis tem ignição própria e funciona sem as outras.",
    ),
    at(
        C::Atalanta,
        0,
        7,
        &[C::Niobe],
        2341,
        "Só perde corrida para os próprios mísseis.",
    ),
    at(
        C::Theia,
        6,
        7,
        &[C::Ozza],
        2342,
        "A proa em arco envolve o alvo antes da salva de foguetes.",
    ),
    at(
        C::Sekhmet,
        4,
        7,
        &[C::Latona],
        2344,
        "Escolhe um alvo no começo da batalha e não troca até acabar com ele.",
    ),
    at(
        C::Juno,
        1,
        7,
        &[C::Sedna, C::Niobe],
        2346,
        "O leque de placas confunde o radar enquanto as Harpias saem por baixo.",
    ),
    at(
        C::Ishtar,
        3,
        8,
        &[C::Lakshmi],
        2348,
        "Parece uma formação de cinco naves até alguém notar que elas não se separam.",
    ),
    at(
        C::Nike,
        5,
        8,
        &[C::Theia, C::Latona],
        2350,
        "As asas são de blindagem e recebem os tiros que iriam para o reator.",
    ),
    at(
        C::Ovda,
        3,
        9,
        &[C::Ishtar],
        2355,
        "O Comitê inteiro cabe a bordo e já se reuniu ali no meio de uma batalha.",
    ),
    at(
        C::Lada,
        2,
        9,
        &[C::Tellus, C::Ishtar],
        2357,
        "Guarda noventa e dois mísseis perfurantes e costuma gastar todos no mesmo couraçado.",
    ),
    at(
        C::Aphrodite,
        4,
        9,
        &[C::Sekhmet, C::Ishtar],
        2360,
        "Fez o disparo mais rápido já registrado. As pétalas blindadas existem para ela sobreviver a ele.",
    ),
    at(
        C::Atla,
        6,
        9,
        &[C::Theia],
        2363,
        "As placas do casco se abrem quando o calor aperta e se fecham quando começam os tiros.",
    ),
    at(
        C::Vesta,
        1,
        9,
        &[C::Juno, C::Atalanta],
        2366,
        "As oito portas do anel ficam viradas para o inimigo, e as Harpias já saem no rumo.",
    ),
    at(
        C::Hestia,
        5,
        3,
        &[C::Thetis],
        2315,
        "O Comitê encomendou quarenta Tétis e só depois pensou em quem iria consertá-las.",
    ),
    at(
        C::Metis,
        5,
        6,
        &[C::Diana],
        2335,
        "As barbatanas que escondiam a tripulação da Diana viraram uma antena que esconde a esquadra.",
    ),
    at(
        C::Asteria,
        0,
        10,
        &[C::Atalanta],
        2369,
        "É uma caçadora com o tamanho de um cruzador, e os pilotos ainda brigam pela cadeira da frente.",
    ),
    at(
        C::Devana,
        4,
        10,
        &[C::Aphrodite],
        2371,
        "Os dois canos disparam com meio segundo de diferença, porque juntos trincavam os vidros da ponte.",
    ),
    at(
        C::Louhi,
        2,
        10,
        &[C::Lada],
        2372,
        "Cada dedo guarda trinta mísseis, e o comandante decide quantos mostra.",
    ),
    at(
        C::Ulfrun,
        6,
        10,
        &[C::Atla],
        2373,
        "O fio do machado tem noventa metros de altura. Quem olha de frente não vê mais nada.",
    ),
    at(
        C::Lachesis,
        3,
        10,
        &[C::Ovda],
        2374,
        "Mede o fio antes do corte: três proas procuram o mesmo alvo de três lugares.",
    ),
    at(
        C::Penthesilea,
        0,
        11,
        &[C::Asteria],
        2376,
        "Os dois braços cobrem de canhões tudo o que voa ao lado da nave.",
    ),
    at(
        C::Parvati,
        4,
        11,
        &[C::Devana],
        2378,
        "O cano tem duzentos e vinte metros, e as pétalas protegem quem mira.",
    ),
    at(
        C::Tahmina,
        2,
        11,
        &[C::Louhi],
        2379,
        "As tampas dos silos abrem fileira por fileira, como a plateia de um teatro que se levanta.",
    ),
    at(
        C::Nemesis,
        6,
        11,
        &[C::Ulfrun],
        2380,
        "O Comitê a manda aos planetas que atrasam o imposto. Costuma bastar.",
    ),
    at(
        C::Atropos,
        3,
        11,
        &[C::Lachesis],
        2383,
        "Corta o que as outras duas fiaram e mediram. O Diretório não construiu a segunda.",
    ),
    at(
        C::Moira,
        1,
        11,
        &[C::Vesta],
        2384,
        "Cada anel tem a sua esquadrilha, o seu refeitório e a sua opinião sobre os outros dois.",
    ),
];

/// The Free Front never planned anything: every ship was something else first.
const SATURN_ERAS: [Era; 6] = [
    era("Naves de trabalho", 2288, 2304, 0),
    era("Levante dos estaleiros", 2305, 2316, 2),
    era("Anos de cerco", 2317, 2331, 4),
    era("Economia de guerra", 2332, 2348, 6),
    era("Últimas trincheiras", 2349, 2368, 8),
    era("Cidades que navegam", 2369, 2384, 10),
];

static SATURN: [Place; 55] = [
    at(
        C::Pandora,
        3,
        0,
        &[],
        2288,
        "Rebocava gelo até alguém soldar uma railgun embaixo e chamar aquilo de marinha.",
    ),
    at(
        C::Daphnis,
        2,
        0,
        &[],
        2292,
        "O estaleiro amarra catorze mísseis a um motor e a uma cabine e a entrega no mesmo dia.",
    ),
    at(
        C::Pan,
        0,
        0,
        &[],
        2294,
        "Espantava piratas dos anéis. Hoje os piratas também usam.",
    ),
    at(
        C::Loge,
        6,
        1,
        &[],
        2298,
        "Demolia asteroides, e o bate-estacas continua montado na proa.",
    ),
    at(
        C::Prometheus,
        2,
        1,
        &[C::Daphnis, C::Pandora],
        2300,
        "Levava combustível de uma lua a outra e aproveitou o espaço para guardar mísseis.",
    ),
    at(
        C::Atlas,
        0,
        1,
        &[C::Pan],
        2301,
        "É um rebocador que ganhou uma gaiola de canhões por cima.",
    ),
    at(
        C::Methone,
        4,
        1,
        &[C::Pandora],
        2303,
        "Antes da guerra, o acelerador dela jogava minério para a refinaria.",
    ),
    at(
        C::Albiorix,
        3,
        2,
        &[C::Pandora, C::Prometheus],
        2305,
        "A milícia perdeu os planos, então cada uma sai do estaleiro um pouco diferente.",
    ),
    at(
        C::Paaliaq,
        2,
        2,
        &[C::Prometheus],
        2306,
        "Dos doze contêineres, três ainda levam comida.",
    ),
    at(
        C::Anthe,
        4,
        2,
        &[C::Methone],
        2307,
        "Sobrou de um guindaste depois que venderam o resto dele.",
    ),
    at(
        C::Hati,
        6,
        2,
        &[C::Loge],
        2308,
        "Os maçaricos que cortavam rocha ao lado da pá agora cortam cascos.",
    ),
    at(
        C::Telesto,
        0,
        3,
        &[C::Atlas],
        2310,
        "A antena que procurava água passou a procurar mísseis.",
    ),
    at(
        C::Siarnaq,
        3,
        3,
        &[C::Albiorix],
        2311,
        "É uma refinaria inteira, e ninguém conseguiu apagar as chamas.",
    ),
    at(
        C::Hyperion,
        2,
        3,
        &[C::Paaliaq, C::Albiorix],
        2312,
        "Os três silos guardavam fertilizante. A tripulação evita perguntar o que mudou.",
    ),
    at(
        C::Pallene,
        4,
        3,
        &[C::Anthe],
        2313,
        "Quando falta munição, ela atira pedra de verdade.",
    ),
    at(
        C::Mimas,
        6,
        3,
        &[C::Hati],
        2315,
        "O escudo de sucata é tão grosso que já serviu de porto.",
    ),
    at(
        C::Helene,
        1,
        4,
        &[C::Atlas],
        2317,
        "Mineiros dormiam nela. Os oito canhões no telhado vieram depois.",
    ),
    at(
        C::Polydeuces,
        0,
        4,
        &[C::Telesto],
        2318,
        "Soldaram duas patrulhas batidas uma na outra, e o resultado voa melhor que as originais.",
    ),
    at(
        C::Erriapus,
        3,
        4,
        &[C::Siarnaq],
        2319,
        "Fazia travessia de passageiros, e a lista de horários ainda está na parede.",
    ),
    at(
        C::Narvi,
        5,
        4,
        &[C::Pallene, C::Mimas],
        2320,
        "Os braços do guindaste agora seguram torres no lugar da carga.",
    ),
    at(
        C::Skoll,
        6,
        4,
        &[C::Mimas],
        2321,
        "As três cabeças de broca já abriram um cruzador de ponta a ponta.",
    ),
    at(
        C::Dione,
        3,
        5,
        &[C::Erriapus],
        2323,
        "Foi um transatlântico de luxo. Tiraram quase tudo, mas o piano ficou.",
    ),
    at(
        C::Tarvos,
        2,
        5,
        &[C::Hyperion],
        2324,
        "Os tambores de mísseis giram com o mecanismo de uma betoneira.",
    ),
    at(
        C::Kiviuq,
        4,
        5,
        &[C::Pallene, C::Erriapus],
        2326,
        "O canhão era novo. O resto da nave foi montado em volta dele com o que havia.",
    ),
    at(
        C::Bestla,
        6,
        5,
        &[C::Skoll],
        2328,
        "A tripulação prendeu asteroides no costado para economizar em blindagem.",
    ),
    at(
        C::Calypso,
        0,
        6,
        &[C::Polydeuces, C::Tarvos],
        2333,
        "É proibido fumar a bordo: os anéis de canhões ficam entre os tanques de um petroleiro.",
    ),
    at(
        C::Iapetus,
        2,
        6,
        &[C::Tarvos, C::Dione],
        2334,
        "Os quatro tanques que levavam lixo industrial agora levam mísseis de longo alcance.",
    ),
    at(
        C::Ijiraq,
        3,
        6,
        &[C::Dione],
        2336,
        "Era um estaleiro que cansou de esperar as naves voltarem para o conserto.",
    ),
    at(
        C::Enceladus,
        4,
        6,
        &[C::Kiviuq],
        2338,
        "Tem dois porões, três torres e um sindicato que decide os turnos.",
    ),
    at(
        C::Bergelmir,
        5,
        6,
        &[C::Skoll, C::Narvi],
        2339,
        "Escavava túneis de metrô e hoje atravessa fragatas do mesmo jeito.",
    ),
    at(
        C::Ymir,
        2,
        7,
        &[C::Iapetus],
        2341,
        "Mineraram o níquel de um asteroide e guardaram oitenta mísseis no espaço que sobrou.",
    ),
    at(
        C::Janus,
        0,
        7,
        &[C::Calypso],
        2342,
        "Tem uma ponte em cada ponta porque o casco demora demais para virar.",
    ),
    at(
        C::Skathi,
        4,
        7,
        &[C::Enceladus],
        2344,
        "As luzes de bordo se apagam a cada tiro dos três aceleradores de minério.",
    ),
    at(
        C::Thrymr,
        6,
        7,
        &[C::Bestla, C::Bergelmir],
        2345,
        "Usa blocos de gelo no lugar de placas e os congela de novo depois da batalha.",
    ),
    at(
        C::Farbauti,
        1,
        7,
        &[C::Iapetus, C::Tarqeq],
        2347,
        "Os galpões deste trem de minério se abrem de lado para soltar os Carrapatos.",
    ),
    at(
        C::Titan,
        3,
        8,
        &[C::Ijiraq],
        2350,
        "Metade da tripulação nasceu a bordo desta cidade com motor.",
    ),
    at(
        C::Aegir,
        6,
        8,
        &[C::Thrymr],
        2352,
        "Quatro motores que não combinam empurram uma fortaleza com quatro torres em cruz.",
    ),
    at(
        C::Epimetheus,
        0,
        9,
        &[C::Janus],
        2354,
        "As famílias ainda moram no habitat giratório, atrás de dezessete canhões.",
    ),
    at(
        C::Fenrir,
        2,
        9,
        &[C::Ymir, C::Titan],
        2356,
        "Leva cento e vinte mísseis e prefere soltá-los aos bandos.",
    ),
    at(
        C::Surtur,
        3,
        9,
        &[C::Titan],
        2359,
        "A fundição a bordo nunca apagou e produz os projéteis durante a viagem.",
    ),
    at(
        C::Fornjot,
        4,
        9,
        &[C::Skathi, C::Titan],
        2361,
        "O cano atravessa uma montanha, e foi mais fácil levar a montanha junto.",
    ),
    at(
        C::Hyrrokkin,
        1,
        9,
        &[C::Farbauti, C::Janus],
        2364,
        "Doze Carrapatos saem cantando o mesmo hino pela proa aberta deste tambor.",
    ),
    at(
        C::Suttung,
        5,
        3,
        &[C::Hati],
        2314,
        "Levava cerveja para as minas em três tonéis. Dois agora têm munição, e ninguém fala do terceiro.",
    ),
    at(
        C::Tarqeq,
        1,
        5,
        &[C::Helene],
        2330,
        "Era o radiotelescópio de Encélado. A Frente o soltou do chão e virou a antena para o inimigo.",
    ),
    at(
        C::Bebhionn,
        3,
        10,
        &[C::Surtur],
        2369,
        "Três transatlânticos sem passageiros foram amarrados com cabo de elevador. O piano ficou.",
    ),
    at(
        C::Beli,
        2,
        10,
        &[C::Fenrir],
        2370,
        "As caixas crescem para os lados porque ninguém achou lugar para elas no meio.",
    ),
    at(
        C::Aegaeon,
        0,
        10,
        &[C::Epimetheus],
        2371,
        "Cada braço tinha uma broca. Hoje tem um canhão e o nome de quem trabalhava nele.",
    ),
    at(
        C::Geirrod,
        4,
        10,
        &[C::Fornjot],
        2373,
        "Prensava placas de casco em Mimas. Agora as atira pela outra ponta.",
    ),
    at(
        C::Gridr,
        6,
        10,
        &[C::Aegir],
        2374,
        "Partia cometas para vender a água. O gelo da proa é o último pedaço que sobrou.",
    ),
    at(
        C::Eggther,
        0,
        11,
        &[C::Aegaeon],
        2375,
        "Era o forte que vigiava a divisa de Encélado. A Frente levou a divisa junto com ele.",
    ),
    at(
        C::Mundilfari,
        2,
        11,
        &[C::Beli],
        2377,
        "Os silos giram no eixo de um elevador espacial que nunca ficou pronto.",
    ),
    at(
        C::Thiazzi,
        4,
        11,
        &[C::Geirrod],
        2379,
        "Os dois canos vieram da mesma montanha e contam histórias diferentes sobre quem furou melhor.",
    ),
    at(
        C::Skrymir,
        6,
        11,
        &[C::Gridr],
        2380,
        "Escavaram meia lua para morar nela. Quando a guerra chegou, puseram motores.",
    ),
    at(
        C::Alvaldi,
        3,
        11,
        &[C::Bebhionn],
        2382,
        "O estaleiro fugiu com quatro naves ainda nas carreiras, e todas entraram na conta do casco.",
    ),
    at(
        C::Jarnsaxa,
        1,
        11,
        &[C::Hyrrokkin],
        2384,
        "Os caças são consertados, armados e lançados sem que ninguém precise fechar a doca.",
    ),
];

/// Everything on the board of a nation.
pub fn board(faction: Faction) -> &'static [Place] {
    match faction {
        Faction::Earth => &EARTH,
        Faction::Venus => &VENUS,
        Faction::Saturn => &SATURN,
    }
}

pub fn eras(faction: Faction) -> &'static [Era; 6] {
    match faction {
        Faction::Earth => &EARTH_ERAS,
        Faction::Venus => &VENUS_ERAS,
        Faction::Saturn => &SATURN_ERAS,
    }
}

/// Place of a class; none for what no tree offers.
pub fn place(class: ShipClass) -> Option<&'static Place> {
    board(class.faction())
        .iter()
        .find(|place| place.class == class)
}

/// Ships that open the way to this one. Having any of them is enough.
pub fn parents(class: ShipClass) -> &'static [ShipClass] {
    place(class).map_or(&[], |place| place.parents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ship_has_one_place_of_its_own() {
        for faction in Faction::ALL {
            let board = board(faction);
            assert_eq!(board.len(), ShipClass::of(faction).count());
            for class in ShipClass::of(faction) {
                let count = board.iter().filter(|place| place.class == class).count();
                assert_eq!(count, 1, "{class:?}");
            }
            for (index, place) in board.iter().enumerate() {
                assert!(place.column < COLUMNS && place.row < ROWS, "{place:?}");
                let taken = board[..index]
                    .iter()
                    .any(|other| (other.column, other.row) == (place.column, place.row));
                assert!(!taken, "{:?} sits on another ship", place.class);
            }
        }
    }

    #[test]
    fn ways_run_forward_and_cross_no_ship() {
        for faction in Faction::ALL {
            let board = board(faction);
            for child in board {
                for parent in child.parents {
                    let parent = place(*parent).expect("on a board");
                    assert_eq!(parent.class.faction(), faction, "{:?}", child.class);
                    assert!(
                        parent.row < child.row,
                        "{:?} to {:?}",
                        parent.class,
                        child.class
                    );
                    assert!(
                        parent.class.rank() <= child.class.rank(),
                        "{:?} to {:?}",
                        parent.class,
                        child.class
                    );
                    // The line leaves the parent, turns below it and drops along the child's
                    // column, which has to be clear all the way.
                    let blocked = board.iter().find(|other| {
                        other.column == child.column
                            && other.row > parent.row
                            && other.row < child.row
                    });
                    assert!(
                        blocked.is_none(),
                        "{:?} to {:?} runs over {:?}",
                        parent.class,
                        child.class,
                        blocked.map(|other| other.class)
                    );
                }
            }
        }
    }

    #[test]
    fn years_follow_the_eras_and_stories_fit_two_lines() {
        for faction in Faction::ALL {
            let eras = eras(faction);
            for pair in eras.windows(2) {
                assert!(pair[0].until < pair[1].from && pair[0].row < pair[1].row);
            }
            for place in board(faction) {
                let era = eras.iter().rev().find(|era| era.row <= place.row);
                let era = era.expect("an era");
                assert!(
                    (era.from..=era.until).contains(&place.year),
                    "{:?}: {} is not in {}",
                    place.class,
                    place.year,
                    era.name
                );
                assert!(place.story.chars().count() <= 118, "{:?}", place.class);
                for parent in place.parents {
                    let older = super::place(*parent).expect("place").year;
                    assert!(
                        older <= place.year,
                        "{:?} is older than its parent",
                        place.class
                    );
                }
            }
        }
    }
}
