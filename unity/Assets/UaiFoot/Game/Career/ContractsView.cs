using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>Contracts and money (E04-04): the squad with who is leaving, and what the last round paid.</summary>
    public sealed class ContractsView : CareerScreen
    {
        private readonly ScrollView list;
        private readonly Label bill, answer;

        public ContractsView(App app) : base(app, MarketUi.Page, "Contracts")
        {
            MarketUi.Style(Root);
            Content.Add(MarketUi.Tabs(app, MarketTab.Contracts));
            bill = Ui.Text("", "bold t24 contracts-bill");
            answer = Ui.Text("", "badge bold contracts-answer hidden");
            list = new ScrollView();
            list.AddToClassList("grow");
            var head = Line("contract-head", "Nome", "Idade", "Força", "Salário", "Termina", "Moral");
            head.Insert(0, Ui.Element("contract-gap"));
            head.Add(Ui.Element("contract-buttons-gap"));
            Content.Add(Ui.Element("panel contracts-panel", bill, head, list, answer));

            MoneyLine round = Career.State.LastRound ?? new MoneyLine();
            Content.Add(Ui.Element("panel contracts-money",
                Ui.Text("Última rodada", "j t28"),
                Money("TV", round.Tv), Money("Bilheteria", round.Gate), Money("Bicho", round.WinBonus),
                Money("Folha", -System.Math.Abs(round.Wages)), Money("Outros", round.Other)));
            Build();
        }

        private static VisualElement Money(string name, int value) =>
            Ui.Element("money-line", Ui.Text(name, "semi"), Ui.Text(MarketUi.Money(value), "bold t24"));

        private static VisualElement Line(string classes, params string[] cells)
        {
            var line = Ui.Element("contract-line " + classes);
            string[] widths = { "cell-name", "cell-small", "cell-small", "cell-money", "cell-money", "cell-small" };
            for (int i = 0; i < cells.Length; i++)
                line.Add(Ui.Text(cells[i], "one-line " + widths[i]));
            return line;
        }

        private void Build()
        {
            int club = Career.State.ClubId, limit = Career.MaxWageBill(club);
            bill.text = "Folha por rodada " + MarketUi.Money(Career.WageBill(club))
                + (limit > 0 ? " (limite " + MarketUi.Money(limit) + ")" : "");
            list.Clear();
            var ids = new List<int>(Career.Squad(club));
            ids.Sort((a, b) => Career.StrengthOf(b).CompareTo(Career.StrengthOf(a)));
            int index = 0;
            foreach (int id in ids)
            {
                PlayerState state = System.Array.Find(Career.State.Players, p => p.Id == id);
                if (state == null)
                    continue;
                bool last = state.ContractYear <= Career.State.Year;
                var line = Line(index++ % 2 == 1 ? "zebra" : "",
                    Career.NameOf(id), Career.Age(id).ToString(), Career.StrengthOf(id).ToString(),
                    MarketUi.Money(state.Wage),
                    // the word as well as the colour
                    last ? "neste ano" : state.ContractYear.ToString(), state.Morale.ToString());
                if (last)
                {
                    line[4].AddToClassList("contract-ending");
                    line.Insert(0, ApproachUi.Piece("market/icon-contract", 2));
                }
                else
                {
                    line.Insert(0, Ui.Element("contract-gap"));
                }
                bool listed = Career.State.Listings?.Exists(l => l.PlayerId == id) ?? false;
                int playerId = id;
                line.Add(CareerUi.Button(app, "Renovar", () => Renew(playerId), "contract-button contract-renew", "renew-" + id));
                line.Add(CareerUi.Button(app, listed ? "Tirar da venda" : "Pôr à venda", () =>
                {
                    Told(Career.List(playerId, !listed));
                }, "contract-button contract-list", "list-" + id));
                line.Add(CareerUi.Button(app, "Dispensar", () => CareerUi.Confirm(app, Root,
                    "Dispensar " + Career.NameOf(playerId) + "? Custa " + MarketUi.Money(Career.ReleaseCost(playerId))
                    + " e ele sai hoje.", "Dispensar", () => Told(Career.Release(playerId))),
                    "contract-button contract-release", "release-" + id));
                list.Add(line);
            }
        }

        // two taps: the button, then how long
        private void Renew(int playerId)
        {
            VisualElement box = MarketUi.Window(Root, "market-note", null, out System.Action close);
            void Offer(bool longer)
            {
                close();
                Told(Career.Renew(playerId, longer));
            }
            Button two = CareerUi.Button(app, "2 anos, salário da tabela", () => Offer(false), "btn-primary", "renew-short");
            box.Add(Ui.Element("panel note-panel",
                Ui.Text("Renovar com " + Career.NameOf(playerId), "j t36"),
                two,
                CareerUi.Button(app, "3 anos, +20%", () => Offer(true), null, "renew-long"),
                CareerUi.Button(app, "Voltar", close, null, "renew-back")));
            two.schedule.Execute(() => two.Focus());
        }

        private void Told(MarketResult result)
        {
            app.SaveCareer();
            answer.text = result.Message;
            answer.RemoveFromClassList("hidden");
            app.Play(result.Ok ? "clique" : "erro");
            RefreshFrame();
            KeepFocus(Build);
        }
    }
}
