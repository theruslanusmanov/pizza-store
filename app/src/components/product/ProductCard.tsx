import "./ProductCard.css";
import type {Product} from "../main/Main.tsx";

export function ProductCard({product}: {product: Product}) {
    return (
        <>
            <div className="product">
                <div className="product__pic"></div>
                <div className="product__description">
                    {product.name}
                </div>
                <div className="product__price">$100</div>
            </div>
        </>
    )
}