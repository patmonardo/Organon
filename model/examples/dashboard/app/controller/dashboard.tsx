import { Card } from "@graphics/card/card";
import { DashboardModel } from "@model/dashboard";
import { DashboardView } from "@view/dashboard";

export class DashboardController {
  static async displayCards() {
    try {
      const totals = await DashboardModel.getCardData();
      return DashboardView.formatCardData(totals).map(card => <Card key={card.type} {...card} />);
    } catch (error) {
      console.error("Could not load dashboard totals", error);
      return <p role="alert" className="col-span-full">Dashboard totals are unavailable.</p>;
    }
  }
}
