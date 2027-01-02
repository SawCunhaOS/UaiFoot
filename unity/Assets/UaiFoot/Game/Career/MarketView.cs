using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Position = UaiFoot.Core.Position;

namespace UaiFoot.Game
{
    /// <summary>The market: the search (E04-01) and my own deals.</summary>
    public sealed class MarketView : CareerScreen
    {
        private const int RowHeight = 56, DealsShown = 10;

        private static readonly int[] Prices = { 0, 100, 250, 500, 1000, 2500, 5000, 10000 };
        private static readonly (int Min, int Max, string Text)[] Ages =
            { (0, 0, "Qualquer"), (0, 21, "Até 21"), (22, 27, "22 a 27"), (28, 0, "28 ou mais") };

        // kept between visits of one run: the search is not typed again after each talk
        private static MarketFilter filter = new MarketFilter();

        private readonly MarketTab tab;
        private readonly List<MarketRow> rows = new List<MarketRow>();
        private readonly ActorStage stage = new ActorStage();
        private ListView list;
        private VisualElement filters, card, banner, empty, body;
        private int selected;
        private SpriteActor man;

        public MarketView(App app, int playerId = -1, MarketTab tab = MarketTab.Search)
            : base(app, MarketUi.Page, "Market")
        {
            this.tab = tab == MarketTab.Deals ? MarketTab.Deals : MarketTab.Search;
            selected = playerId;
            MarketUi.Style(Root);
            Content.Add(MarketUi.Tabs(app, this.tab));
            banner = Ui.Element("panel market-banner");
            Content.Add(banner);
            body = Ui.Element("market-body");
            Content.Add(body);
            BuildBanner();
            if (this.tab == MarketTab.Search)
                BuildSearch();
            else
                BuildDeals();
        }

        private void BuildBanner()
        {
            banner.Clear();
            WindowInfo window = Career.Window;
            string when = window.Open ? "Janela aberta: " + MarketUi.DaysLeft(window.DaysLeft).ToLowerInvariant()
                : "Janela fechada: só dá para assinar com quem está livre"
                  + (window.NextOpens > 0 ? ". Abre em " + CareerUi.ShortDate(window.NextOpens) : "");
            banner.Add(Ui.Text(when, "bold t24 banner-when one-line"));
            int club = Career.State.ClubId, bill = Career.WageBill(club), limit = Career.MaxWageBill(club);
            banner.Add(Ui.Text("Caixa " + MarketUi.Money(Career.Cash), Career.Cash < 0 ? "badge bold arrow-down" : "badge bold"));
            banner.Add(Ui.Text("Folha " + MarketUi.Money(bill) + (limit > 0 ? " de " + MarketUi.Money(limit) : ""), "semi t24"));
            if (limit > 0)
                banner.Add(Ui.Meter(Mathf.Clamp(Mathf.CeilToInt(10f * bill / limit), 0, 10)));
        }

        // ---- search ----

        private void BuildSearch()
        {
            filters = Ui.Element("panel market-filters");
            var middle = Ui.Element("panel market-list");
            card = Ui.Element("panel market-card");
            body.Add(filters);
            body.Add(middle);
            body.Add(card);

            var head = Ui.Element("market-head");
            foreach ((string text, MarketSort sort, string name) in new[]
            {
                ("Nome", MarketSort.Name, "name"), ("Força", MarketSort.Strength, "strength"),
                ("Idade", MarketSort.Age, "age"), ("Pedido", MarketSort.Price, "price"),
            })
            {
                head.Add(CareerUi.Button(app, text, () =>
                {
                    filter.Sort = sort;
                    Search();
                    MarkSort(head);
                }, "head-" + name, "sort-" + name));
            }
            middle.Add(head);
            MarkSort(head);

            list = new ListView
            {
                fixedItemHeight = RowHeight,
                virtualizationMethod = CollectionVirtualizationMethod.FixedHeight,
                selectionType = SelectionType.Single,
                makeItem = () => Ui.Element("market-row"),
                bindItem = Bind,
                itemsSource = rows,
            };
            list.name = "market-rows";
            list.AddToClassList("grow");
            list.selectionChanged += _ =>
            {
                if (list.selectedIndex < 0 || list.selectedIndex >= rows.Count)
                    return;
                selected = rows[list.selectedIndex].PlayerId;
                BuildCard();
            };
            // Enter on a row goes on to the offer
            list.itemsChosen += _ => Root.Q<Button>("market-offer")?.Focus();
            middle.Add(list);

            empty = Ui.Element("market-empty", EmptyState.Build("Ninguém assim no mercado. Tente aumentar o preço.",
                CareerUi.Button(app, "Limpar os filtros", () =>
                {
                    filter = new MarketFilter { Sort = filter.Sort };
                    BuildFilters();
                    Search();
                }, "btn-primary", "market-clear")));
            middle.Add(empty);

            BuildFilters();
            Search();
        }

        private static void MarkSort(VisualElement head)
        {
            int at = filter.Sort == MarketSort.Name ? 0 : filter.Sort == MarketSort.Strength ? 1
                : filter.Sort == MarketSort.Age ? 2 : 3;
            for (int i = 0; i < head.childCount; i++)
                head[i].EnableInClassList("btn-on", i == at);
        }

        private void Search()
        {
            rows.Clear();
            rows.AddRange(Career.Search(filter));
            list.style.display = rows.Count > 0 ? DisplayStyle.Flex : DisplayStyle.None;
            empty.style.display = rows.Count > 0 ? DisplayStyle.None : DisplayStyle.Flex;
            list.RefreshItems();
            int at = rows.FindIndex(r => r.PlayerId == selected);
            if (at < 0)
                at = rows.Count > 0 ? 0 : -1;
            selected = at < 0 ? -1 : rows[at].PlayerId;
            if (at >= 0)
            {
                list.SetSelectionWithoutNotify(new[] { at });
                list.schedule.Execute(() => list.ScrollToItem(at));
            }
            BuildCard();
        }

        // a row is reused: everything in it is put again, and it has no handler of its own
        private void Bind(VisualElement line, int index)
        {
            line.Clear();
            MarketRow row = rows[index];
            line.EnableInClassList("zebra", index % 2 == 1);
            if (row.ClubId >= 0)
                line.Add(Ui.Element("row-face", Ui.Crest(app.Data.GetClub(row.ClubId), 1)));
            else
                line.Add(Ui.Element("row-face", ApproachUi.Piece("market/icon-free", 3)));
            line.Add(Ui.Element("row-who",
                Ui.Text(Career.NameOf(row.PlayerId), "bold one-line"),
                Ui.Text(row.DoorClosed ? DoorText(row.PlayerId) : MarketUi.ClubName(app.Data, row.ClubId), "one-line")));
            line.Add(Ui.Text(Ui.PositionName(app.Data.GetPlayer(row.PlayerId).NaturalPosition), "bold row-pos"));
            line.Add(Ui.Text(row.Strength.ToString(), "bold row-number"));
            line.Add(Ui.Text(row.Age.ToString(), "row-age"));
            line.Add(Ui.Text(row.ClubId < 0 ? "Livre" : MarketUi.Money(row.Asking), "semi row-price"));
        }

        private string DoorText(int playerId)
        {
            ClosedDoor door = Career.State.Doors?.Find(d => d.PlayerId == playerId);
            return door == null ? "Porta fechada" : "Porta fechada até " + CareerUi.ShortDate(door.Until);
        }

        private void BuildFilters()
        {
            filters.Clear();
            filters.Add(Ui.Text("Posição", "j t28"));
            var grid = Ui.Element("pos-grid");
            foreach (Position position in (Position[])Enum.GetValues(typeof(Position)))
            {
                Button chip = CareerUi.Button(app, Ui.PositionName(position), () =>
                {
                    filter.Position = filter.Position == position ? (Position?)null : position;
                    Refilter();
                }, "pos-chip", "pos-" + position);
                chip.EnableInClassList("btn-on", filter.Position == position);
                Ui.Markable(chip);
                grid.Add(chip);
            }
            filters.Add(grid);

            int price = Mathf.Max(0, Array.IndexOf(Prices, filter.MaxPrice));
            filters.Add(Ui.Text("Preço até", "j t28"));
            filters.Add(Ui.Element("price-row",
                CareerUi.Button(app, "<", () =>
                {
                    filter.MaxPrice = Prices[(price + Prices.Length - 1) % Prices.Length];
                    Refilter();
                }, "step", "price-less"),
                Ui.Text(filter.MaxPrice == 0 ? "sem limite" : MarketUi.Money(filter.MaxPrice), "bold price-value"),
                CareerUi.Button(app, ">", () =>
                {
                    filter.MaxPrice = Prices[(price + 1) % Prices.Length];
                    Refilter();
                }, "step", "price-more")));

            int age = Mathf.Max(0, Array.FindIndex(Ages, a => a.Min == filter.MinAge && a.Max == filter.MaxAge));
            filters.Add(CareerUi.Button(app, "Idade: " + Ages[age].Text, () =>
            {
                (filter.MinAge, filter.MaxAge, _) = Ages[(age + 1) % Ages.Length];
                Refilter();
            }, null, "age"));
            Toggle("Cabe no caixa", filter.Affordable, on => filter.Affordable = on, "affordable");
            Toggle("Livres", filter.FreeOnly, on => filter.FreeOnly = on, "free");
            Toggle("Empréstimo", filter.LoanOnly, on => filter.LoanOnly = on, "loan");
        }

        private void Toggle(string text, bool value, Action<bool> set, string name)
        {
            Button box = Ui.Checkbox(text, value, on =>
            {
                app.Play("clique");
                set(on);
                Search();
            });
            box.name = name;
            filters.Add(box);
        }

        private void Refilter()
        {
            KeepFocus(BuildFilters);
            Search();
        }

        private void BuildCard()
        {
            card.Clear();
            man = null;
            MarketRow row = rows.Find(r => r.PlayerId == selected);
            if (row == null)
            {
                card.Add(Ui.Text("Escolha alguém na lista.", "semi t24 card-line"));
                return;
            }
            Player player = app.Data.GetPlayer(row.PlayerId);
            var spot = Ui.Element("card-man");
            stage.Dispose();
            man = stage.Add(spot, Dress(row.ClubId, row.PlayerId), 7);
            card.Add(spot);
            card.Add(Ui.Text(Career.NameOf(row.PlayerId), "j t36 card-line one-line"));
            card.Add(Ui.Text(Ui.PositionName(player.NaturalPosition) + " · " + MarketUi.Hint(row.Hint), "semi t24 card-line"));
            foreach (Position position in BestPositions(row.PlayerId, player.NaturalPosition))
            {
                int strength = Career.StrengthAt(row.PlayerId, position);
                card.Add(Ui.Element("card-strength",
                    Ui.Text(Ui.PositionName(position), "bold card-position"),
                    Ui.Meter((strength + 5) / 10),
                    Ui.Text(strength.ToString(), "bold card-number")));
            }
            Compare(row);
            card.Add(Ui.Text(row.ClubId < 0 ? "Livre: não há o que pagar"
                : MarketUi.ClubName(app.Data, row.ClubId) + " pede " + MarketUi.Money(row.Asking), "bold t24 card-line"));
            if (row.DoorClosed)
                card.Add(Ui.Text(DoorText(row.PlayerId), "badge bold"));
            card.Add(Ui.Element("grow"));
            card.Add(CareerUi.Button(app, "Fazer proposta", () => Offer(row.PlayerId, false), "btn-primary", "market-offer"));
            if (row.ClubId >= 0)
                card.Add(CareerUi.Button(app, "Pedir emprestado", () => Offer(row.PlayerId, true), null, "market-loan"));
        }

        // him and my man of the position, line by line
        private void Compare(MarketRow row)
        {
            int rival = MarketUi.Rival(Career, row.PlayerId);
            string name = rival < 0 ? null : CareerUi.LastName(Career.NameOf(rival));
            card.Add(Ui.Text(MarketUi.Compare(rival < 0 ? 0 : row.Strength - Career.StrengthOf(rival), name),
                "bold card-line card-versus"));
            PlayerState mine = rival < 0 ? null : Career.Player(rival);
            PlayerState his = Career.Player(row.PlayerId);
            card.Add(Pair("", "Ele", name ?? "Seu", "bold"));
            card.Add(Pair("Força", row.Strength.ToString(), mine == null ? "-" : Career.StrengthOf(rival).ToString(), ""));
            card.Add(Pair("Idade", row.Age.ToString(), mine == null ? "-" : Career.Age(rival).ToString(), ""));
            card.Add(Pair("Salário", MarketUi.Money(row.Wage), mine == null ? "-" : MarketUi.Money(mine.Wage), ""));
            card.Add(Pair("Contrato", row.ClubId < 0 || his.ContractYear <= 0 ? "-" : his.ContractYear.ToString(),
                mine == null ? "-" : mine.ContractYear.ToString(), ""));
        }

        private static VisualElement Pair(string what, string his, string mine, string classes) =>
            Ui.Element("card-pair",
                Ui.Text(what, "card-pair-what one-line"),
                Ui.Text(his, "card-pair-value one-line " + classes),
                Ui.Text(mine, "card-pair-value one-line " + classes));

        private List<Position> BestPositions(int playerId, Position natural)
        {
            var positions = new List<Position>();
            foreach (Position position in (Position[])Enum.GetValues(typeof(Position)))
            {
                if ((position == Position.Gol) == (natural == Position.Gol))
                    positions.Add(position);
            }
            positions.Sort((a, b) => a == natural ? -1 : b == natural ? 1
                : Career.StrengthAt(playerId, b).CompareTo(Career.StrengthAt(playerId, a)));
            if (positions.Count > 3)
                positions.RemoveRange(3, positions.Count - 3);
            return positions;
        }

        private KitColors Dress(int clubId, int playerId)
        {
            int look = Career.LookOf(playerId);
            if (clubId >= 0)
                return ActorStage.Colors(app.Data.GetClub(clubId).Kits[0], look);
            // a free agent wears nobody's shirt
            KitColors colors = ActorStage.Colors(MyClub.Kits[0], look);
            KitColors plain = KitPainter.Team("#f5f5f5", "#324b59", "#f5f5f5");
            plain.Skin = colors.Skin;
            plain.Hair = colors.Hair;
            return plain;
        }

        private void Offer(int playerId, bool loan)
        {
            Negotiation deal = Career.Open(playerId, loan);
            if (deal == null)
            {
                Tell(Career.Refusal);
                return;
            }
            NegotiationDesk.Open(app, Root, deal, signed =>
            {
                RefreshFrame();
                BuildBanner();
                Search();
            });
        }

        // why there is no talk, with the agent's word when it is a closed door
        private void Tell(string reason)
        {
            VisualElement box = MarketUi.Window(Root, "market-note", null, out Action close);
            bool door = rows.Find(r => r.PlayerId == selected)?.DoorClosed ?? false;
            var panel = Ui.Element("panel note-panel");
            if (door)
                panel.Add(Ui.Text(TableLines.Say(TableLines.DoorClosed, selected + Career.State.Date), "semi t24 note-words"));
            panel.Add(Ui.Text(reason ?? "Agora não dá.", "bold t24 note-words"));
            Button ok = CareerUi.Button(app, "Voltar", close, "btn-primary", "note-ok");
            panel.Add(ok);
            box.Add(panel);
            ok.schedule.Execute(() => ok.Focus());
        }

        // ---- my deals ----

        private void BuildDeals()
        {
            body.Clear();
            var bids = new ScrollView();
            var listed = new ScrollView();
            var done = new ScrollView();
            foreach ((string title, ScrollView view) in new[]
            {
                ("Propostas abertas", bids), ("À venda", listed), ("Últimos negócios", done),
            })
            {
                view.AddToClassList("grow");
                body.Add(Ui.Element("panel deals-column", Ui.Element("panel-bar", Ui.Text(title, "j t36 on-dark")), view));
            }

            foreach (Bid bid in Career.OpenBids ?? new List<Bid>())
            {
                Bid open = bid;
                bids.Add(CareerUi.Button(app,
                    CareerUi.LastName(Career.NameOf(bid.PlayerId)) + ": " + MarketUi.Money(bid.Price),
                    () => BidWindow.Open(app, Root, open, () =>
                    {
                        RefreshFrame();
                        BuildBanner();
                        KeepFocus(BuildDeals);
                    }), "deal-button", "bid-" + bid.Id));
            }
            if (bids.childCount == 0)
                bids.Add(Nobody("tiao", "Tião", "Tião: ninguém ligou ainda. O telefone tá funcionando, eu testei."));

            foreach (Listing listing in Career.State.Listings ?? new List<Listing>())
            {
                int id = listing.PlayerId;
                listed.Add(CareerUi.Button(app, CareerUi.LastName(Career.NameOf(id)) + " · tirar da venda", () =>
                {
                    Career.List(id, false);
                    app.SaveCareer();
                    KeepFocus(BuildDeals);
                }, "deal-button", "unlist-" + id));
            }
            if (listed.childCount == 0)
                listed.Add(Nobody("ze", "Zé", "Zé: ninguém à venda. Bom, que eu já bordei o nome de todo mundo."));

            List<Deal> deals = Career.State.Deals ?? new List<Deal>();
            for (int i = deals.Count - 1; i >= 0 && done.childCount < DealsShown; i--)
            {
                Deal deal = deals[i];
                if (deal.From != Career.State.ClubId && deal.To != Career.State.ClubId)
                    continue;
                string words = MarketUi.DealWords(app.Data, deal, Career.NameOf(deal.PlayerId));
                if (words != null)
                    done.Add(Ui.Text(CareerUi.ShortDate(deal.Date) + " · " + words, "deal-line"));
            }
            if (done.childCount == 0)
                done.Add(Nobody("presi", "Astolfo", "Astolfo: nenhum negócio ainda. O cofre agradece."));
        }

        private static VisualElement Nobody(string code, string name, string line) =>
            Ui.Element("deals-empty",
                SeasonArt.Portrait(code, name, "neutral", 4),
                Ui.Text(line, "semi t24 deals-empty-words"));

        public override void Update(float dt)
        {
            base.Update(dt);
            if (man != null)
                stage.Tick(Motion.Time, app.Still);
        }

        public override void Dispose() => stage.Dispose();
    }
}
